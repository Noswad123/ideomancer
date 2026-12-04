//! Closed negative certificate for one raw-byte attached assignment comment.
//!
//! CPython 3.12.11 Grammar/python.gram parses the optional sign as ordinary
//! expression factor: '+' factor constructs UAdd, '-' factor constructs USub,
//! not the pattern rule signed_number. The unsigned NUMBER builds a Constant;
//! its 1..=64 decimal digits are below the 640-digit conversion threshold.
//! A sign builds an AST UnaryOp, not a computed signed value. The assignment RHS
//! is built before NEW_TYPE_COMMENT (not necessarily an Assign node).
//! `_PyPegen_new_type_comment` then strictly decodes the actual TYPE_COMMENT;
//! the pegen error indicator preserves UnicodeDecodeError, and pegen.c returns
//! a non-SyntaxError before its second pass. The helper reports absent lineno as
//! zero and rolls back to the module baseline without visiting. This proves only
//! this closed domain, not general negative precedence or production parity.
use super::{failures, source::ByteSourceDomain, type_comments};
use ruff_python_parser::byte::AcceptedByteModule;
use ruff_python_parser::TokenKind;
use ruff_text_size::{Ranged, TextRange};

pub(super) const MALFORMED_ATTACHED_ASSIGNMENT: &str =
    "malformed UTF-8 attached assignment type comment";

fn tick(check: &mut dyn FnMut() -> bool) -> Result<(), failures::Error> {
    if check() {
        Err(failures::Error::Cancelled)
    } else {
        Ok(())
    }
}

pub(super) fn inspect(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    inspect_detailed(owner, domain, budget, check).map_err(failures::Error::erase)
}

pub(super) fn inspect_detailed(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    let Some(witness) = prove_simple_assignment_comment_detailed(owner, domain, budget, check)?
    else {
        return Ok(None);
    };
    budget(std::mem::size_of::<Proof<'_, '_, '_>>())?;
    let bytes = witness.owner().original_bytes();
    let Some(raw) =
        type_comments::raw_comment_payload(bytes, witness.comment_range(), &mut || tick(check))?
    else {
        return Ok(None);
    };
    if raw.ignore {
        return Ok(None);
    }
    let payload = &bytes[raw.payload.start().to_usize()..raw.payload.end().to_usize()];
    for _ in payload.chunks(256) {
        tick(check)?;
    }
    // Safe UTF-8 validation is linear and uninterruptible, bounded here by 2 MiB.
    if std::str::from_utf8(payload).is_ok() {
        return Ok(None);
    }
    let proof = Proof {
        _owner: witness.owner(),
    };
    tick(check)?;
    Ok(Some(proof.into_failure()))
}

// Structural evidence only: no type-comment classification or failure authority.
// Private fields bind the validated range to the same accepted source owner.
pub(super) struct SimpleAssignmentComment<'owner, 'src, 'check> {
    owner: &'owner AcceptedByteModule<'src, 'check>,
    comment_range: TextRange,
}

impl<'owner, 'src, 'check> SimpleAssignmentComment<'owner, 'src, 'check> {
    pub(super) fn owner(&self) -> &'owner AcceptedByteModule<'src, 'check> {
        self.owner
    }

    pub(super) fn comment_range(&self) -> TextRange {
        self.comment_range
    }
}

#[allow(dead_code)] // Retained legacy seam; nested inspectors use the detailed witness.
pub(super) fn prove_simple_assignment_comment<'owner, 'src, 'check>(
    owner: &'owner AcceptedByteModule<'src, 'check>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<SimpleAssignmentComment<'owner, 'src, 'check>>, failures::Error> {
    prove_simple_assignment_comment_detailed(owner, domain, budget, check)
        .map_err(failures::Error::erase)
}

pub(super) fn prove_simple_assignment_comment_detailed<'owner, 'src, 'check>(
    owner: &'owner AcceptedByteModule<'src, 'check>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<SimpleAssignmentComment<'owner, 'src, 'check>>, failures::Error> {
    tick(check)?;
    if domain != ByteSourceDomain::OriginalBytes {
        return Ok(None);
    }
    let tokens = owner.tokens();
    // The owned recorder removes EOF, retaining the real or synthetic Newline.
    // Do not skip trivia or infer raw coverage from token kinds alone.
    let (sign_index, int_index, comment_index, newline_index) = match tokens.len() {
        5 if tokens[2].kind() == TokenKind::Int
            && tokens[3].kind() == TokenKind::Comment
            && tokens[4].kind() == TokenKind::Newline =>
        {
            (None, 2, 3, 4)
        }
        6 if matches!(tokens[2].kind(), TokenKind::Plus | TokenKind::Minus)
            && tokens[3].kind() == TokenKind::Int
            && tokens[4].kind() == TokenKind::Comment
            && tokens[5].kind() == TokenKind::Newline =>
        {
            (Some(2), 3, 4, 5)
        }
        _ => return Ok(None),
    };
    if tokens[0].kind() != TokenKind::Name
        || tokens[1].kind() != TokenKind::Equal
        || tokens[0].start().to_usize() != 0
    {
        return Ok(None);
    }
    let bytes = owner.original_bytes();
    if bytes.len() > 2 * 1024 * 1024 {
        return Err(failures::ResourceSite::AssignmentSource.error(
            failures::ResourceCause::Bound {
                used: 0,
                requested: bytes.len(),
                limit: 2 * 1024 * 1024,
            },
        ));
    }
    // Conservative cumulative compatibility-working charge, before any linear
    // scan; no allocation, payload copy, retained batch state or later refund.
    budget(
        bytes
            .len()
            .checked_add(std::mem::size_of::<SimpleAssignmentComment<'_, '_, '_>>())
            .ok_or_else(|| {
                failures::ResourceSite::AssignmentCharge
                    .error(failures::ResourceCause::ArithmeticOverflow)
            })?,
    )?;
    let name_end = tokens[0].end().to_usize();
    let equal_start = tokens[1].start().to_usize();
    let equal_end = tokens[1].end().to_usize();
    let (sign_start, sign_end) = sign_index.map_or((equal_end, equal_end), |index| {
        (
            tokens[index].start().to_usize(),
            tokens[index].end().to_usize(),
        )
    });
    let int_start = tokens[int_index].start().to_usize();
    let int_end = tokens[int_index].end().to_usize();
    let comment_start = tokens[comment_index].start().to_usize();
    let comment_end = tokens[comment_index].end().to_usize();
    if !(0 < name_end
        && name_end <= equal_start
        && equal_start < equal_end
        && equal_end <= sign_start
        && sign_start <= sign_end
        && sign_end <= int_start
        && int_start < int_end
        && int_end <= comment_start
        && comment_start < comment_end
        && comment_end <= bytes.len())
        || &bytes[equal_start..equal_end] != b"="
        || !(1..=64).contains(&(int_end - int_start))
        || tokens[newline_index].start().to_usize() != comment_end
        || tokens[newline_index].end().to_usize() != bytes.len()
        || !matches!(&bytes[comment_end..], b"" | b"\n" | b"\r" | b"\r\n")
    {
        return Ok(None);
    }
    if let Some(index) = sign_index {
        let expected: &[u8] = match tokens[index].kind() {
            TokenKind::Plus => b"+",
            TokenKind::Minus => b"-",
            _ => return Ok(None),
        };
        if &bytes[sign_start..sign_end] != expected {
            return Ok(None);
        }
    }
    // Cover every raw byte, including opaque payload: no NUL or hidden physical
    // line, join, indentation, non-ASCII identifier or unrecorded punctuation.
    for (chunk_index, chunk) in bytes.chunks(256).enumerate() {
        tick(check)?;
        for (offset, &byte) in chunk.iter().enumerate() {
            let at = chunk_index
                .checked_mul(256)
                .and_then(|start| start.checked_add(offset))
                .ok_or_else(|| {
                    failures::ResourceSite::AssignmentCoordinate
                        .error(failures::ResourceCause::ArithmeticOverflow)
                })?;
            if byte == 0 || (at < comment_end && matches!(byte, b'\r' | b'\n')) {
                return Ok(None);
            }
            let valid = if at < name_end {
                if at == 0 {
                    byte.is_ascii_alphabetic() || byte == b'_'
                } else {
                    byte.is_ascii_alphanumeric() || byte == b'_'
                }
            } else if at < equal_start
                || (equal_end..sign_start).contains(&at)
                || (sign_end..int_start).contains(&at)
                || (int_end..comment_start).contains(&at)
            {
                matches!(byte, b' ' | b'\t')
            } else if (int_start..int_end).contains(&at) {
                byte.is_ascii_digit() && (bytes[int_start] != b'0' || byte == b'0')
            } else {
                true
            };
            if !valid {
                return Ok(None);
            }
        }
    }
    // Accepted tokens remap contextual match/case/type to Name; no claim about
    // their original lexer kind. Diagnostic-free acceptance excludes hard keywords.
    tick(check)?;
    Ok(Some(SimpleAssignmentComment {
        owner,
        comment_range: tokens[comment_index].range(),
    }))
}

// Only inspect can construct this owner-bound proof, after full raw coverage.
// It never escapes this module or retains a payload.
struct Proof<'owner, 'src, 'check> {
    _owner: &'owner AcceptedByteModule<'src, 'check>,
}

impl Proof<'_, '_, '_> {
    fn into_failure(self) -> failures::Failure {
        failures::Failure {
            exception: failures::Exception::UnicodeDecodeError,
            line: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use failures::{Error, ResourceCause, ResourceSite};
    use ruff_python_ast::PythonVersion;
    use ruff_python_parser::byte::{parse_module_checked, ByteParseLimits};
    use ruff_python_parser::{Mode, ParseOptions};
    use std::cell::RefCell;

    fn options() -> ParseOptions {
        ParseOptions::from(Mode::Module)
            .with_target_version(PythonVersion::PY312)
            .with_ast_only(true)
    }

    #[test]
    fn detailed_assignment_source_cap_uses_accepted_owner() {
        let mut bytes = b"x=1 # type: ".to_vec();
        bytes.resize(2 * 1024 * 1024 + 1, b'x');
        let mut limits = ByteParseLimits::default();
        limits.lexer.input_bytes = bytes.len();
        let mut parser_check = || false;
        let owner = parse_module_checked(&bytes, options(), limits, &mut parser_check).unwrap();
        let expected = || {
            ResourceSite::AssignmentSource.error(ResourceCause::Bound {
                used: 0,
                requested: bytes.len(),
                limit: 2 * 1024 * 1024,
            })
        };
        let domain = ByteSourceDomain::OriginalBytes;
        for detailed in [false, true] {
            let mut budget = |_| panic!("source cap must precede charging");
            let mut check = || false;
            let result = if detailed {
                inspect_detailed(&owner, domain, &mut budget, &mut check)
            } else {
                inspect(&owner, domain, &mut budget, &mut check)
            };
            assert_eq!(
                result,
                Err(if detailed {
                    expected()
                } else {
                    expected().erase()
                })
            );
            let result = if detailed {
                prove_simple_assignment_comment_detailed(&owner, domain, &mut budget, &mut check)
            } else {
                prove_simple_assignment_comment(&owner, domain, &mut budget, &mut check)
            };
            assert_eq!(
                result.err(),
                Some(if detailed {
                    expected()
                } else {
                    expected().erase()
                })
            );
        }
    }

    #[test]
    fn detailed_assignment_results_and_control_traces_match_legacy() {
        #[derive(Debug, PartialEq, Eq)]
        enum Outcome {
            Witness(TextRange),
            Failure(failures::Failure),
        }

        for (bytes, admitted) in [
            (b"x=1 # type: \xff\n".to_vec(), true),
            (b"x=- 1 # type: \xff\n".to_vec(), true),
            (b"x=1 # type: int\n".to_vec(), true),
            (
                [
                    format!("x={} # type: ", "1".repeat(64)).into_bytes(),
                    b"\xff\n".to_vec(),
                ]
                .concat(),
                true,
            ),
            (format!("x={} # type: ", "1".repeat(65)).into_bytes(), false),
            (b"x=1+2 # type: \xff\n".to_vec(), false),
        ] {
            let mut parser_check = || false;
            let owner = parse_module_checked(
                &bytes,
                options(),
                ByteParseLimits::default(),
                &mut parser_check,
            )
            .unwrap();
            for witness in [false, true] {
                let run = |detailed, cancel_at, fail_at, typed| {
                    // None is a poll; Some(amount) is a debit, preserving interleaving.
                    let trace = RefCell::new(Vec::new());
                    let mut polls = 0;
                    let mut debits = 0;
                    let mut check = || {
                        trace.borrow_mut().push(None);
                        polls += 1;
                        polls == cancel_at
                    };
                    let mut budget = |amount| {
                        trace.borrow_mut().push(Some(amount));
                        debits += 1;
                        if debits == fail_at {
                            Err(if typed {
                                ResourceSite::InspectorSource.error(ResourceCause::Bound {
                                    used: 11,
                                    requested: 13,
                                    limit: 17,
                                })
                            } else {
                                Error::ResourceLimit
                            })
                        } else {
                            Ok(())
                        }
                    };
                    let domain = ByteSourceDomain::OriginalBytes;
                    let result = match (witness, detailed) {
                        (false, false) => inspect(&owner, domain, &mut budget, &mut check)
                            .map(|v| v.map(Outcome::Failure)),
                        (false, true) => inspect_detailed(&owner, domain, &mut budget, &mut check)
                            .map(|v| v.map(Outcome::Failure)),
                        (true, false) => {
                            prove_simple_assignment_comment(&owner, domain, &mut budget, &mut check)
                                .map(|v| v.map(|w| Outcome::Witness(w.comment_range())))
                        }
                        (true, true) => prove_simple_assignment_comment_detailed(
                            &owner,
                            domain,
                            &mut budget,
                            &mut check,
                        )
                        .map(|v| v.map(|w| Outcome::Witness(w.comment_range()))),
                    };
                    (result, trace.into_inner())
                };
                let baseline = run(false, 0, 0, false);
                assert_eq!(run(true, 0, 0, false), baseline);
                if witness && admitted {
                    let range = owner.tokens()[owner.tokens().len() - 2].range();
                    assert_eq!(baseline.0, Ok(Some(Outcome::Witness(range))));
                } else {
                    let expected = (admitted && bytes.contains(&0xff)).then_some(Outcome::Failure(
                        failures::Failure {
                            exception: failures::Exception::UnicodeDecodeError,
                            line: 0,
                        },
                    ));
                    assert_eq!(baseline.0, Ok(expected));
                }
                let polls = baseline.1.iter().filter(|event| event.is_none()).count();
                let debits = baseline.1.len() - polls;
                for cancel_at in 1..=polls {
                    let legacy = run(false, cancel_at, 0, false);
                    assert_eq!(legacy.0, Err(Error::Cancelled));
                    assert_eq!(run(true, cancel_at, 0, false), legacy);
                }
                for fail_at in 1..=debits {
                    let legacy = run(false, 0, fail_at, false);
                    assert_eq!(legacy.0, Err(Error::ResourceLimit));
                    assert_eq!(run(true, 0, fail_at, false), legacy);
                    let (result, trace) = run(true, 0, fail_at, true);
                    assert_eq!(
                        result,
                        Err(ResourceSite::InspectorSource.error(ResourceCause::Bound {
                            used: 11,
                            requested: 13,
                            limit: 17
                        },))
                    );
                    assert_eq!(trace, legacy.1);
                    assert_eq!(
                        (result.map_err(Error::erase), trace),
                        run(false, 0, fail_at, true)
                    );
                }
            }
        }
    }
}
