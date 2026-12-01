use super::*;
use sha2::{Digest, Sha256};
use std::cell::Cell;

#[test]
fn selection_origins_distinguish_tokenizer_cookies_from_finite_utf8_aliases() {
    for (bytes, origin) in [
        (b"".as_slice(), SelectionOrigin::Default),
        (b"\xef\xbb\xbf", SelectionOrigin::Default),
        (b"# no cookie\n", SelectionOrigin::Default),
        (
            b"# coding: utf-8\n",
            SelectionOrigin::TokenizerCanonicalCookie,
        ),
        (
            b"# coding: UTF_8\n",
            SelectionOrigin::TokenizerCanonicalCookie,
        ),
        (
            b"\xef\xbb\xbf# coding: utf_8_suffix\n",
            SelectionOrigin::TokenizerCanonicalCookie,
        ),
        (
            b"# coding: utf-8-anything\n",
            SelectionOrigin::TokenizerCanonicalCookie,
        ),
    ] {
        let prepared =
            prepare_byte_source(bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        assert_eq!(
            prepared.selection(),
            SourceSelection {
                encoding: Encoding::Utf8,
                origin,
            }
        );
        assert!(!prepared.selection().requires_eager_utf8_decode());
    }
    for name in [
        "cp65001",
        "u8",
        "utf",
        "utf8",
        "utf8_ucs2",
        "utf8_ucs4",
        "utf__8",
        "utf__8_sig",
    ] {
        let mut bytes = format!("# coding: {name}\n").into_bytes();
        bytes.extend_from_slice(b"# malformed \xff\n");
        let prepared =
            prepare_byte_source(&bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        assert_eq!(
            prepared.selection(),
            SourceSelection {
                encoding: Encoding::Utf8,
                origin: SelectionOrigin::FiniteRegistryCookie,
            },
            "{name}"
        );
        assert!(prepared.selection().requires_eager_utf8_decode());
    }
}

#[test]
fn cookie_normalization_and_bom_conflict_still_precede_registry_lookup() {
    for name in ["UTF8", "--u8--", "UTF__8", "utf8.ucs2", "utf8.ucs4"] {
        let bytes = format!("# coding: {name}\n");
        let prepared =
            prepare_byte_source(bytes.as_bytes(), bytes.len(), &mut |_| Ok(()), &mut || {
                false
            })
            .unwrap();
        assert_eq!(prepared.selection().encoding, Encoding::Utf8, "{name}");
        assert_eq!(
            prepared.selection().origin,
            SelectionOrigin::FiniteRegistryCookie,
            "{name}"
        );
    }
    for (name, expected) in [
        ("utf.8", Error::UnresolvedCodec),
        ("utf__8.sig", Error::UnresolvedCodec),
        ("not_a_codec", Error::UnresolvedCodec),
        ("shift_jis", Error::UnsupportedCodec),
        (
            "rot13",
            Error::Syntax {
                line: 0,
                reason: NON_TEXT_CODEC,
            },
        ),
        (
            "undefined",
            Error::Syntax {
                line: 0,
                reason: UNDEFINED_CODEC,
            },
        ),
    ] {
        let bytes = format!("# coding: {name}\n");
        assert_eq!(
            prepare_byte_source(
                bytes.as_bytes(),
                bytes.len(),
                &mut |_| panic!("failed selection must not reserve"),
                &mut || false,
            )
            .unwrap_err(),
            expected,
            "{name}"
        );
    }
    for name in ["utf8", "utf__8_sig", "utf.8", "not_a_codec", "rot13"] {
        let bytes = format!("\u{feff}# coding: {name}\n");
        let mut selection_polls = 0;
        let mut cancel = || {
            selection_polls += 1;
            false
        };
        checkpoint(&mut cancel).unwrap();
        assert!(cookie(&bytes.as_bytes()[3..], &mut cancel)
            .unwrap()
            .is_some());
        let mut polls = 0;
        assert_eq!(
            prepare_byte_source(
                bytes.as_bytes(),
                bytes.len(),
                &mut |_| panic!("BOM conflict must not reserve"),
                &mut || {
                    polls += 1;
                    false
                },
            )
            .unwrap_err(),
            Error::Syntax {
                line: 0,
                reason: BOM_CONFLICT,
            }
        );
        assert_eq!(polls, selection_polls, "lookup polled for {name}");
    }
}

#[test]
fn cookie_eligibility_eof_and_current_physical_line_stops_are_preserved() {
    for bytes in [
        b"# coding: utf8".as_slice(),
        b"#!/synthetic\r\n# coding: utf8",
        b" \t\x0c\r# coding=utf8\r",
        b"# coding:\n# coding: utf8\n",
        b"# coding: utf8\0 coding: latin-1\n",
        b"#\0 coding: latin-1\n# coding: utf8\n",
    ] {
        let prepared =
            prepare_byte_source(bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        assert_eq!(
            prepared.selection().origin,
            SelectionOrigin::FiniteRegistryCookie,
            "{bytes:?}"
        );
        assert!(prepared.selection().requires_eager_utf8_decode());
        assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
    }
    for bytes in [
        b"value=1\n# coding: utf8\n".as_slice(),
        b"value=1 # coding: utf8\n",
        b"# first\n# second\n# coding: utf8\n",
        b"#\0 coding: utf8",
        b"# Coding: utf8\n",
        b"# coding : utf8\n",
        b"# coding:\x0cutf8\n",
        b"# coding:",
        b"# coding: ;",
    ] {
        let prepared =
            prepare_byte_source(bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        assert_eq!(prepared.selection().origin, SelectionOrigin::Default);
        assert!(!prepared.selection().requires_eager_utf8_decode());
    }
    let bytes = b"# coding: utf-8 coding: utf8\n";
    let prepared = prepare_byte_source(bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
    assert_eq!(
        prepared.selection().origin,
        SelectionOrigin::TokenizerCanonicalCookie
    );
}

#[test]
fn eager_gate_is_a_true_noop_for_default_canonical_and_non_utf8_sources() {
    // Preparation leaves NUL policy to the caller; eager validation requires
    // the caller to reject it first, so these views are not passed to that gate.
    for bytes in [
        b"# opaque \xff\0\n".as_slice(),
        b"\xef\xbb\xbf# opaque \xff\0\n",
        b"# coding: UTF_8\n# \xff\0\n",
        b"# coding: utf8\n# \xff\0\n",
    ] {
        let mut reserved = None;
        let prepared = prepare_byte_source(
            bytes,
            bytes.len(),
            &mut |size| {
                assert!(reserved.replace(size).is_none());
                Ok(())
            },
            &mut || false,
        )
        .unwrap();
        assert_eq!(reserved, Some(bytes.len()));
        assert_eq!(prepared.domain(), ByteSourceDomain::OriginalBytes);
        assert_eq!(prepared.bytes(), bytes);
        assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
        assert_eq!(prepared.allocation_bytes(), 0);
    }
    for bytes in [
        b"# opaque \xff\n".as_slice(),
        b"\xef\xbb\xbf# opaque \xff\n",
        b"# coding: UTF_8\n# \xff\n",
        b"# coding: utf-8-suffix\n# \xff\n",
        b"# coding: ascii\nvalue=1\n",
        b"# coding: latin-1\nvalue=1\n",
        b"# coding: cp1252\nvalue=1\n",
        b"# coding: latin-1\n# \xff\n",
        b"# coding: cp1252\n# \x80\n",
    ] {
        let prepared = prepare_byte_source(bytes, 1024, &mut |_| Ok(()), &mut || false).unwrap();
        assert!(!prepared.selection().requires_eager_utf8_decode());
        if prepared.selection().encoding == Encoding::Utf8 {
            assert_eq!(prepared.domain(), ByteSourceDomain::OriginalBytes);
            assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
        } else {
            assert_eq!(prepared.domain(), ByteSourceDomain::DecodedUtf8);
            if bytes.is_ascii() {
                assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
                assert_eq!(prepared.allocation_bytes(), 0);
            }
        }
        assert_eq!(
            validate_eager_utf8(
                &prepared,
                &mut |_| panic!("no-op gate charged"),
                &mut || panic!("no-op gate polled"),
            ),
            Ok(())
        );
    }
}

#[test]
fn every_finite_utf8_alias_precharges_exact_bytes_for_valid_and_invalid_input() {
    for name in [
        "cp65001",
        "u8",
        "utf",
        "utf8",
        "utf8_ucs2",
        "utf8_ucs4",
        "utf__8",
        "utf__8_sig",
    ] {
        for (tail, expected) in [
            (b"# valid \xc3\xa9\r\n".as_slice(), Ok(())),
            (
                b"# invalid \xff\n",
                Err(Error::Syntax {
                    line: 0,
                    reason: INVALID_UTF8,
                }),
            ),
        ] {
            let mut bytes = format!("# coding: {name}\n").into_bytes();
            bytes.extend_from_slice(tail);
            let mut reserved = None;
            let prepared = prepare_byte_source(
                &bytes,
                bytes.len(),
                &mut |size| {
                    assert!(reserved.replace(size).is_none());
                    Ok(())
                },
                &mut || false,
            )
            .unwrap();
            assert_eq!(reserved, Some(bytes.len()));
            assert_eq!(prepared.domain(), ByteSourceDomain::OriginalBytes);
            assert_eq!(prepared.bytes(), bytes);
            assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
            assert_eq!(prepared.allocation_bytes(), 0);
            let charge = Cell::new(None);
            let mut polls = 0;
            assert_eq!(
                validate_eager_utf8(
                    &prepared,
                    &mut |size| {
                        assert!(charge.replace(Some(size)).is_none());
                        Ok(())
                    },
                    &mut || {
                        polls += 1;
                        if polls > 1 {
                            assert_eq!(charge.get(), Some(bytes.len()));
                        }
                        false
                    },
                ),
                expected,
                "{name} / {tail:?}"
            );
            assert_eq!(charge.get(), Some(bytes.len()));
        }
    }
}

#[test]
fn eager_budget_denial_precedes_linear_validation_after_entry_checkpoint() {
    for tail in [b"valid".as_slice(), b"\xff", b"\xc0\x80", b"\xe2\x82"] {
        let mut bytes = b"# coding: utf8\n".to_vec();
        bytes.extend_from_slice(tail);
        let prepared =
            prepare_byte_source(&bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        for denial in [Error::ResourceLimit, Error::Cancelled] {
            let mut calls = 0;
            let mut polls = 0;
            assert_eq!(
                validate_eager_utf8(
                    &prepared,
                    &mut |size| {
                        calls += 1;
                        assert_eq!(size, bytes.len());
                        Err(denial)
                    },
                    &mut || {
                        polls += 1;
                        assert_eq!(polls, 1, "denied precharge reached validation polling");
                        false
                    },
                ),
                Err(denial)
            );
            assert_eq!(calls, 1);
            assert_eq!(polls, 1);
        }
    }
}

#[test]
fn eager_validation_cancels_at_every_actual_poll_without_recharging() {
    for invalid in [false, true] {
        let mut bytes = b"# coding: utf8\n".to_vec();
        bytes.resize(1025, b' ');
        bytes.extend_from_slice(if invalid { b"\xff" } else { b"x" });
        let prepared =
            prepare_byte_source(&bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        let mut actual_polls = 0;
        let baseline = validate_eager_utf8(&prepared, &mut |_| Ok(()), &mut || {
            actual_polls += 1;
            false
        });
        assert_eq!(
            baseline,
            if invalid {
                Err(Error::Syntax {
                    line: 0,
                    reason: INVALID_UTF8,
                })
            } else {
                Ok(())
            }
        );
        assert!(actual_polls >= bytes.len().div_ceil(256));
        for stop in 1..=actual_polls {
            let charge = Cell::new(None);
            let mut polls = 0;
            assert_eq!(
                validate_eager_utf8(
                    &prepared,
                    &mut |size| {
                        assert!(charge.replace(Some(size)).is_none());
                        Ok(())
                    },
                    &mut || {
                        polls += 1;
                        if polls > 1 {
                            assert_eq!(charge.get(), Some(bytes.len()));
                        }
                        polls == stop
                    },
                ),
                Err(Error::Cancelled)
            );
            assert_eq!(polls, stop);
            assert_eq!(charge.get(), (stop > 1).then_some(bytes.len()));
        }
    }
}

#[test]
fn valid_multibyte_scalars_carry_across_255_256_and_257_without_false_errors() {
    for (offset, scalar) in [
        (255, "\u{e9}"),
        (255, "\u{20ac}"),
        (255, "\u{1f600}"),
        (256, "\u{20ac}"),
        (257, "\u{1f600}"),
    ] {
        let mut bytes = b"# coding: utf8\n".to_vec();
        bytes.resize(offset, b' ');
        bytes.extend_from_slice(scalar.as_bytes());
        // Ending at the scalar also exercises a carried scalar at EOF.
        let prepared =
            prepare_byte_source(&bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        let mut charged = None;
        assert_eq!(
            validate_eager_utf8(
                &prepared,
                &mut |size| {
                    assert!(charged.replace(size).is_none());
                    Ok(())
                },
                &mut || false,
            ),
            Ok(()),
            "offset {offset}, scalar {scalar:?}"
        );
        assert_eq!(charged, Some(bytes.len()));
        assert_eq!(prepared.bytes().as_ptr(), bytes.as_ptr());
        assert_eq!(prepared.allocation_bytes(), 0);
    }
}

#[test]
fn strict_alias_validation_rejects_truncated_overlong_surrogate_and_out_of_range() {
    for (offset, invalid) in [
        (255, b"\xc3".as_slice()),
        (256, b"\xe2\x82"),
        (257, b"\xf0\x9f\x98"),
        (255, b"\xc0\x80"),
        (255, b"\xed\xa0\x80"),
        (255, b"\xf4\x90\x80\x80"),
        (256, b"\x80"),
        (257, b"\xe2x\xac"),
    ] {
        let mut bytes = b"# coding: utf8\r\n# second\r# third\n".to_vec();
        bytes.resize(offset, b' ');
        bytes.extend_from_slice(invalid);
        let prepared =
            prepare_byte_source(&bytes, bytes.len(), &mut |_| Ok(()), &mut || false).unwrap();
        let mut charged = None;
        assert_eq!(
            validate_eager_utf8(
                &prepared,
                &mut |size| {
                    assert!(charged.replace(size).is_none());
                    Ok(())
                },
                &mut || false,
            ),
            Err(Error::Syntax {
                line: 0,
                reason: INVALID_UTF8,
            }),
            "offset {offset}, bytes {invalid:?}"
        );
        assert_eq!(charged, Some(bytes.len()));
    }
}

#[test]
fn selection_is_once_only_and_eager_validation_preserves_original_hash_and_storage() {
    for bytes in [
        b"# coding: utf8\n# \xc3\xa9\r\n".as_slice(),
        b"# first\n# coding: cp1252\nvalue=1\n",
    ] {
        let hash = Sha256::digest(bytes);
        let mut selection_polls = 0;
        let mut cancel = || {
            selection_polls += 1;
            false
        };
        checkpoint(&mut cancel).unwrap();
        let selected_cookie = cookie(bytes, &mut cancel).unwrap();
        select_encoding(selected_cookie, false, &mut cancel).unwrap();
        let mut reservations = 0;
        let mut preparation_polls = 0;
        let prepared = prepare_byte_source(
            bytes,
            bytes.len(),
            &mut |size| {
                reservations += 1;
                assert_eq!(size, bytes.len());
                Ok(())
            },
            &mut || {
                preparation_polls += 1;
                false
            },
        )
        .unwrap();
        let mut decode_polls = 0;
        if prepared.selection().encoding == Encoding::Utf8 {
            decode_polls = 1;
        } else {
            decode_selected(
                bytes,
                prepared.selection().encoding,
                false,
                bytes.len(),
                &mut |_| Ok(()),
                &mut || {
                    decode_polls += 1;
                    false
                },
            )
            .unwrap();
        }
        assert_eq!(preparation_polls, selection_polls + decode_polls);
        assert_eq!(reservations, 1);
        let selection = prepared.selection();
        let domain = prepared.domain();
        let pointer = prepared.bytes().as_ptr();
        assert_eq!(pointer, bytes.as_ptr());
        assert_eq!(prepared.allocation_bytes(), 0);
        validate_eager_utf8(&prepared, &mut |_| Ok(()), &mut || false).unwrap();
        assert_eq!(prepared.selection(), selection);
        assert_eq!(prepared.domain(), domain);
        assert_eq!(prepared.bytes().as_ptr(), pointer);
        assert_eq!(prepared.bytes(), bytes);
        assert_eq!(prepared.allocation_bytes(), 0);
        assert_eq!(Sha256::digest(bytes), hash);
    }
}

#[test]
fn text_decode_retains_alias_zero_line_and_canonical_physical_lines() {
    for (bytes, line) in [
        (b"# coding: utf8\r\n# second\r# \xff\n".as_slice(), 0),
        (b"# coding: utf__8_sig\n# \xff\n", 0),
        (b"# coding: utf-8\r\n# second\r# \xff\n", 3),
        (b"# coding: UTF_8_suffix\n# \xff\n", 2),
        (b"\xef\xbb\xbf# first\r\n# \xff\n", 2),
        (b"# first\n# \xff\n", 2),
    ] {
        assert_eq!(
            decode(
                bytes,
                bytes.len(),
                &mut |_| panic!("strict invalid text must not reserve"),
                &mut || false,
            )
            .unwrap_err(),
            Error::Syntax {
                line,
                reason: INVALID_UTF8,
            }
        );
    }
}
