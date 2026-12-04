//! Closed negative certificates for standalone and attached raw-byte TYPE_IGNORE.
//!
//! Private proof reference: CPython v3.12.11, not a restriction of production
//! Python >=3.12. In Parser/pegen.c, `_PyPegen_fill_token` buffers/skips TYPE_IGNORE
//! rather than strictly decoding it in initialize_token. Grammar/python.gram's
//! file rule consumes optional statements and ENDMARKER, then calls
//! `_PyPegen_make_module`. That action in Parser/action_helpers.c calls
//! `_PyPegen_new_type_comment`, whose strict PyUnicode_DecodeUTF8 fails before
//! TypeIgnore construction. The string tokenizer normalizes/appends newlines;
//! a buffered tag may include an ASCII LF, which cannot repair invalid UTF-8.
//! The non-SyntaxError PyErr is preserved before the parser's second pass.
//!
//! This single-comment file has no competing grammar failure. Its stored ignore
//! lineno (1) is not an exception attribute: UnicodeDecodeError has no lineno, so
//! the helper reports 0 and retains only its module baseline, without visiting.
//! Broader files and later-error precedence are outside this proof.
//!
//! Leading SP/TAB is permitted on this sole comment-only line. In the pinned
//! tokenizer's file-input path, '#' sets blankline before indentation-stack and
//! alternate-column checks, so the prefix creates neither INDENT nor TabError.
//! It does not block encoding cookies: the standalone tag delimiter ban remains
//! essential. Formfeed is excluded from the prefix, not from the opaque tag.
use super::{failures, source::ByteSourceDomain, type_comments};
use ruff_python_parser::byte::AcceptedByteModule;
use ruff_python_parser::TokenKind;
use ruff_text_size::Ranged;

pub(super) const MALFORMED_STANDALONE_IGNORE: &str = "malformed UTF-8 standalone type-ignore tag";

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
    tick(check)?;
    if domain != ByteSourceDomain::OriginalBytes {
        return Ok(None);
    }
    let tokens = owner.tokens();
    // EOF is not retained. Accept no synthetic logical Newline or skipped trivia.
    if !matches!(tokens.len(), 1 | 2) || tokens[0].kind() != TokenKind::Comment {
        return Ok(None);
    }
    let bytes = owner.original_bytes();
    if bytes.len() > 2 * 1024 * 1024 {
        return Err(failures::ResourceSite::StandaloneIgnoreSource.error(
            failures::ResourceCause::Bound {
                used: 0,
                requested: bytes.len(),
                limit: 2 * 1024 * 1024,
            },
        ));
    }
    // Cumulative conservative compatibility-working charge before linear work;
    // no payload allocation/copy, retained batch state or successful-charge refund.
    budget(
        bytes
            .len()
            .checked_add(std::mem::size_of::<Proof<'_, '_, '_>>())
            .ok_or_else(|| {
                failures::ResourceSite::StandaloneIgnoreCharge
                    .error(failures::ResourceCause::ArithmeticOverflow)
            })?,
    )?;
    let comment_start = tokens[0].start().to_usize();
    let comment_end = tokens[0].end().to_usize();
    if !(comment_start < comment_end && comment_end <= bytes.len()) {
        return Ok(None);
    }
    match &bytes[comment_end..] {
        b"" if tokens.len() == 1 => {}
        b"\n" | b"\r" | b"\r\n"
            if tokens.len() == 2
                && tokens[1].kind() == TokenKind::NonLogicalNewline
                && tokens[1].start().to_usize() == comment_end
                && tokens[1].end().to_usize() == bytes.len() => {}
        _ => return Ok(None),
    }
    // Full monotonic raw coverage, independently of accepted token ownership.
    // Only SP/TAB may precede '#'; only the exact tail may contain CR or LF.
    for (chunk_index, chunk) in bytes.chunks(256).enumerate() {
        tick(check)?;
        for (offset, &byte) in chunk.iter().enumerate() {
            let at = chunk_index * 256 + offset;
            if byte == 0
                || (at < comment_end && matches!(byte, b'\r' | b'\n'))
                || (at < comment_start && !matches!(byte, b' ' | b'\t'))
            {
                return Ok(None);
            }
        }
    }
    let Some(raw) =
        type_comments::raw_comment_payload(bytes, tokens[0].range(), &mut || tick(check))?
    else {
        return Ok(None);
    };
    if !raw.ignore {
        return Ok(None);
    }
    let payload_start = raw.payload.start().to_usize();
    let payload_end = raw.payload.end().to_usize();
    if !(0 < payload_start && payload_start <= payload_end && payload_end == comment_end) {
        return Ok(None);
    }
    let payload = &bytes[payload_start..payload_end];
    if !payload.starts_with(b"ignore") {
        return Ok(None);
    }
    let Some(tag_start) = payload_start.checked_add(6) else {
        return Ok(None);
    };
    let Some(tag) = bytes.get(tag_start..comment_end) else {
        return Ok(None);
    };
    let Some(&first) = tag.first() else {
        return Ok(None);
    };
    if !first.is_ascii() || first.is_ascii_alphanumeric() {
        return Ok(None);
    }
    // The shared helper proves the entire prefix is ASCII:
    // '#' + SP/TAB + 'type:' + SP/TAB + 'ignore'. It contains no 'coding';
    // its earlier colon cannot complete a future coding[:=] cookie. Excluding
    // both delimiters anywhere in the tag therefore proves no eligible cookie.
    // Do not skip tag-leading whitespace, underscore, '[' or '#'.
    for chunk in tag.chunks(256) {
        tick(check)?;
        if chunk.iter().any(|&byte| matches!(byte, b':' | b'=')) {
            return Ok(None);
        }
    }
    // Once, safely, after precharging and polling the entire tag. This linear
    // validation is uninterruptible, bounded by 2 MiB, not a hard deadline.
    if std::str::from_utf8(tag).is_ok() {
        return Ok(None);
    }
    let proof = Proof { _owner: owner };
    tick(check)?;
    Ok(Some(proof.into_failure()))
}

pub(super) const MALFORMED_COMMENT_SEQUENCE_IGNORE: &str =
    "malformed UTF-8 comment-sequence type-ignore tag";

pub(super) fn inspect_comment_sequence(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    inspect_comment_sequence_detailed(owner, domain, budget, check).map_err(failures::Error::erase)
}

pub(super) fn inspect_comment_sequence_detailed(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    tick(check)?;
    if domain != ByteSourceDomain::OriginalBytes {
        return Ok(None);
    }
    let tokens = owner.tokens();
    // EOF is not recorded: two comments need at least one physical newline.
    if !(3..=128).contains(&tokens.len()) || tokens[0].kind() != TokenKind::Comment {
        return Ok(None);
    }
    let bytes = owner.original_bytes();
    if bytes.len() > 2 * 1024 * 1024 {
        return Err(failures::ResourceSite::CommentSequenceSource.error(
            failures::ResourceCause::Bound {
                used: 0,
                requested: bytes.len(),
                limit: 2 * 1024 * 1024,
            },
        ));
    }
    // Precharge all linear work and the owner-only certificate; no allocation,
    // payload copy, retained per-line state or successful-charge refund.
    budget(
        bytes
            .len()
            .checked_add(std::mem::size_of::<Proof<'_, '_, '_>>())
            .ok_or_else(|| {
                failures::ResourceSite::CommentSequenceCharge
                    .error(failures::ResourceCause::ArithmeticOverflow)
            })?,
    )?;
    let mut cursor = 0usize;
    let mut index = 0usize;
    let mut lines = 0usize;
    let mut malformed = false;
    while index < tokens.len() {
        tick(check)?;
        let comment = &tokens[index];
        let start = comment.start().to_usize();
        let end = comment.end().to_usize();
        if lines == 64
            || comment.kind() != TokenKind::Comment
            || !(cursor <= start && start < end && end <= bytes.len())
            || bytes[start] != b'#'
        {
            return Ok(None);
        }
        for chunk in bytes[cursor..start].chunks(256) {
            tick(check)?;
            if chunk.iter().any(|&byte| !matches!(byte, b' ' | b'\t')) {
                return Ok(None);
            }
        }
        for chunk in bytes[start..end].chunks(256) {
            tick(check)?;
            if chunk.iter().any(|&byte| matches!(byte, 0 | b'\r' | b'\n')) {
                return Ok(None);
            }
        }
        match type_comments::raw_comment_payload(bytes, comment.range(), &mut || tick(check))? {
            Some(raw) => {
                // An actual TYPE_COMMENT can compete with deferred ignore decoding,
                // even if an earlier tag was malformed. It is never certified here.
                if !raw.ignore {
                    return Ok(None);
                }
                let payload_start = raw.payload.start().to_usize();
                if !(start < payload_start
                    && payload_start <= end
                    && raw.payload.end().to_usize() == end
                    && bytes[payload_start..end].starts_with(b"ignore"))
                {
                    return Ok(None);
                }
                let Some(tag_start) = payload_start.checked_add(6) else {
                    return Ok(None);
                };
                let Some(tag) = bytes.get(tag_start..end) else {
                    return Ok(None);
                };
                if tag
                    .first()
                    .is_some_and(|byte| !byte.is_ascii() || byte.is_ascii_alphanumeric())
                {
                    return Ok(None);
                }
                // The fixed ASCII prefix has no 'coding'; SP/TAB indentation does
                // not block cookies. Ban both delimiters throughout every tag.
                // Empty/valid tags and formfeed within a tag remain permitted.
                for chunk in tag.chunks(256) {
                    tick(check)?;
                    if chunk.iter().any(|&byte| matches!(byte, b':' | b'=')) {
                        return Ok(None);
                    }
                }
                // Safe, precharged, uninterruptible validation (at most 2 MiB).
                // Do not short-circuit validation of later tags after a bad one.
                if std::str::from_utf8(tag).is_err() {
                    malformed = true;
                }
            }
            None => {
                // Ordinary comments must neither fail decoding nor name a cookie.
                for chunk in bytes[start + 1..end].chunks(256) {
                    tick(check)?;
                    if chunk
                        .iter()
                        .any(|&byte| !byte.is_ascii() || matches!(byte, b':' | b'='))
                    {
                        return Ok(None);
                    }
                }
            }
        }
        lines += 1;
        index += 1;
        cursor = end;
        if index == tokens.len() {
            // Only the final comment may omit its physical newline.
            if cursor != bytes.len() {
                return Ok(None);
            }
        } else {
            tick(check)?;
            let newline = &tokens[index];
            let newline_end = newline.end().to_usize();
            if newline.kind() != TokenKind::NonLogicalNewline
                || newline.start().to_usize() != cursor
                || !(cursor < newline_end && newline_end <= bytes.len())
                || !matches!(&bytes[cursor..newline_end], b"\n" | b"\r" | b"\r\n")
            {
                return Ok(None);
            }
            cursor = newline_end;
            index += 1;
        }
    }
    if cursor != bytes.len() || !(2..=64).contains(&lines) || !malformed {
        return Ok(None);
    }
    // Independent whole-module proof, CPython v3.12.11: each comment-only line
    // sets blankline before indentation/alternate-column checks, even for mixed
    // SP/TAB. Full coverage excludes code, joins, BOM, NUL and blank physical
    // lines. The first two lines cannot carry cookies by the prefix/delimiter
    // predicates above. _PyPegen_fill_token filters buffered TYPE_IGNOREs;
    // ordinary comments/valid tags introduce no grammar error. The empty file
    // grammar reaches ENDMARKER, then _PyPegen_make_module strictly decodes stored
    // ignores in order, failing at the first bad tag. Normalized/appended ASCII
    // newlines cannot repair it. UDE has no lineno: helper line 0, no visitor.
    // The 64-line cap bounds this private proof, not Python or parser quotas.
    let proof = Proof { _owner: owner };
    tick(check)?;
    Ok(Some(proof.into_failure()))
}

// Separate constructors establish their own whole-module shape/cookie predicates.
// Only the fixed UDE@0 conclusion is shared; neither owner nor tag escapes.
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

pub(super) const MALFORMED_ATTACHED_ASSIGNMENT_IGNORE: &str =
    "malformed UTF-8 attached assignment type-ignore tag";

pub(super) fn inspect_attached_assignment(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    inspect_attached_assignment_detailed(owner, domain, budget, check)
        .map_err(failures::Error::erase)
}

pub(super) fn inspect_attached_assignment_detailed(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    let Some(witness) = super::byte_type_comment_failure::prove_simple_assignment_comment_detailed(
        owner, domain, budget, check,
    )?
    else {
        return Ok(None);
    };
    budget(std::mem::size_of::<Proof<'_, '_, '_>>())?;
    let bytes = witness.owner().original_bytes();
    let comment_range = witness.comment_range();
    let comment_end = comment_range.end().to_usize();
    let Some(raw) = type_comments::raw_comment_payload(bytes, comment_range, &mut || tick(check))?
    else {
        return Ok(None);
    };
    if !raw.ignore {
        return Ok(None);
    }
    let payload_start = raw.payload.start().to_usize();
    if !(0 < payload_start
        && payload_start <= comment_end
        && raw.payload.end().to_usize() == comment_end
        && bytes[payload_start..comment_end].starts_with(b"ignore"))
    {
        return Ok(None);
    }
    let Some(tag_start) = payload_start.checked_add(6) else {
        return Ok(None);
    };
    let Some(tag) = bytes.get(tag_start..comment_end) else {
        return Ok(None);
    };
    let Some(&first) = tag.first() else {
        return Ok(None);
    };
    if !first.is_ascii() || first.is_ascii_alphanumeric() {
        return Ok(None);
    }
    // The classifier proves an ASCII prefix through 'ignore', confining any
    // malformed UTF-8 to the complete tag. The name at byte zero makes this line
    // cookie-ineligible: CPython get_coding_spec returns before the comment.
    // Unlike standalone D2 inspect, ':' and '=' in the tag need no ban; D2's
    // delimiter ban is unchanged.
    for _ in tag.chunks(256) {
        tick(check)?;
    }
    // Safe linear validation is precharged but uninterruptible, at most 2 MiB.
    if std::str::from_utf8(tag).is_ok() {
        return Ok(None);
    }
    // CPython v3.12.11 _PyPegen_fill_token buffers/skips TYPE_IGNORE. The remaining
    // Name Equal [Plus|Minus] NUMBER NEWLINE ENDMARKER parses an ordinary Assign
    // without a type comment. Grammar/python.gram uses expression factor '+'
    // factor -> UAdd / '-' factor -> USub, not the pattern rule signed_number.
    // The unsigned NUMBER builds a Constant with <=64 decimal digits, below the
    // 640-digit conversion threshold; a sign builds an AST UnaryOp, not a computed
    // signed value. This Assign reaches ENDMARKER; _PyPegen_make_module strictly
    // decodes the buffered tag before TypeIgnore/Module creation. On this nonblank
    // line the tag excludes the newline. The non-SyntaxError PyErr survives the
    // second-pass gate. UDE has no lineno: the helper reports zero, retains only
    // its module baseline and runs no visitor.
    let proof = Proof {
        _owner: witness.owner(),
    };
    tick(check)?;
    Ok(Some(proof.into_failure()))
}

pub(super) const MALFORMED_ATTACHED_PASS_IGNORE: &str =
    "malformed UTF-8 attached pass type-ignore tag";

pub(super) fn inspect_attached_pass(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    inspect_attached_pass_detailed(owner, domain, budget, check).map_err(failures::Error::erase)
}

pub(super) fn inspect_attached_pass_detailed(
    owner: &AcceptedByteModule<'_, '_>,
    domain: ByteSourceDomain,
    budget: &mut impl FnMut(usize) -> Result<(), failures::Error>,
    check: &mut dyn FnMut() -> bool,
) -> Result<Option<failures::Failure>, failures::Error> {
    tick(check)?;
    if domain != ByteSourceDomain::OriginalBytes {
        return Ok(None);
    }
    let tokens = owner.tokens();
    // EOF is omitted; the logical Newline is real or zero-width at EOF.
    if tokens.len() != 3
        || tokens[0].kind() != TokenKind::Pass
        || tokens[1].kind() != TokenKind::Comment
        || tokens[2].kind() != TokenKind::Newline
        || tokens[0].start().to_usize() != 0
        || tokens[0].end().to_usize() != 4
    {
        return Ok(None);
    }
    let bytes = owner.original_bytes();
    if bytes.len() > 2 * 1024 * 1024 {
        return Err(failures::ResourceSite::PassIgnoreSource.error(
            failures::ResourceCause::Bound {
                used: 0,
                requested: bytes.len(),
                limit: 2 * 1024 * 1024,
            },
        ));
    }
    // Cumulative conservative charge before any linear work; no payload copy,
    // separate witness, retained batch state or successful-charge refund.
    budget(
        bytes
            .len()
            .checked_add(std::mem::size_of::<Proof<'_, '_, '_>>())
            .ok_or_else(|| {
                failures::ResourceSite::PassIgnoreCharge
                    .error(failures::ResourceCause::ArithmeticOverflow)
            })?,
    )?;
    let comment_start = tokens[1].start().to_usize();
    let comment_end = tokens[1].end().to_usize();
    if !(4 < comment_start && comment_start < comment_end && comment_end <= bytes.len())
        || bytes.get(..4) != Some(b"pass".as_slice())
        || tokens[2].start().to_usize() != comment_end
        || tokens[2].end().to_usize() != bytes.len()
        || !matches!(&bytes[comment_end..], b"" | b"\n" | b"\r" | b"\r\n")
    {
        return Ok(None);
    }
    // Cover every byte independently of token ownership: no hidden line, NUL,
    // formfeed, indentation/BOM, or punctuation in the mandatory SP/TAB gap.
    for (chunk_index, chunk) in bytes.chunks(256).enumerate() {
        tick(check)?;
        for (offset, &byte) in chunk.iter().enumerate() {
            let at = chunk_index * 256 + offset;
            if matches!(byte, 0 | b'\x0c')
                || (at < comment_end && matches!(byte, b'\r' | b'\n'))
                || ((4..comment_start).contains(&at) && !matches!(byte, b' ' | b'\t'))
            {
                return Ok(None);
            }
        }
    }
    let Some(raw) =
        type_comments::raw_comment_payload(bytes, tokens[1].range(), &mut || tick(check))?
    else {
        return Ok(None);
    };
    if !raw.ignore {
        return Ok(None);
    }
    let payload_start = raw.payload.start().to_usize();
    if !(comment_start < payload_start
        && payload_start <= comment_end
        && raw.payload.end().to_usize() == comment_end
        && bytes[payload_start..comment_end].starts_with(b"ignore"))
    {
        return Ok(None);
    }
    let Some(tag_start) = payload_start.checked_add(6) else {
        return Ok(None);
    };
    let Some(tag) = bytes.get(tag_start..comment_end) else {
        return Ok(None);
    };
    let Some(&first) = tag.first() else {
        return Ok(None);
    };
    if !first.is_ascii() || first.is_ascii_alphanumeric() {
        return Ok(None);
    }
    // Byte-zero pass code makes get_coding_spec return before this comment;
    // ':'/'=' cookie-lookalikes are allowed. Do not skip any leading tag byte.
    for _ in tag.chunks(256) {
        tick(check)?;
    }
    // Safe strict validation is precharged but uninterruptible, at most 2 MiB.
    if std::str::from_utf8(tag).is_ok() {
        return Ok(None);
    }
    // CPython v3.12.11 _PyPegen_fill_token buffers/skips TYPE_IGNORE, leaving
    // parser-facing pass NEWLINE ENDMARKER. Grammar/python.gram consumes
    // simple_stmt 'pass' -> simple_stmts !';' NEWLINE -> file ENDMARKER.
    // _PyPegen_make_module then strictly decodes TAG before TypeIgnore/Module;
    // the non-SyntaxError PyErr survives the second-pass gate. UDE has no lineno:
    // the helper reports zero and keeps only its module baseline, with no visitor.
    let proof = Proof { _owner: owner };
    tick(check)?;
    Ok(Some(proof.into_failure()))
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
    fn detailed_ignore_source_caps_use_accepted_owners() {
        for (family, prefix, site) in [
            (
                0,
                b"# type: ignore[".as_slice(),
                ResourceSite::StandaloneIgnoreSource,
            ),
            (
                1,
                b"# ordinary\n# type: ignore[".as_slice(),
                ResourceSite::CommentSequenceSource,
            ),
            (
                2,
                b"x=1 # type: ignore[".as_slice(),
                ResourceSite::AssignmentSource,
            ),
            (
                3,
                b"pass # type: ignore[".as_slice(),
                ResourceSite::PassIgnoreSource,
            ),
        ] {
            let mut bytes = prefix.to_vec();
            bytes.resize(2 * 1024 * 1024 + 1, b'x');
            let mut limits = ByteParseLimits::default();
            limits.lexer.input_bytes = bytes.len();
            let mut parser_check = || false;
            let owner = parse_module_checked(&bytes, options(), limits, &mut parser_check).unwrap();
            for detailed in [false, true] {
                let mut budget = |_| panic!("source cap must precede charging");
                let mut check = || false;
                let domain = ByteSourceDomain::OriginalBytes;
                let result = match (family, detailed) {
                    (0, false) => inspect(&owner, domain, &mut budget, &mut check),
                    (0, true) => inspect_detailed(&owner, domain, &mut budget, &mut check),
                    (1, false) => inspect_comment_sequence(&owner, domain, &mut budget, &mut check),
                    (1, true) => {
                        inspect_comment_sequence_detailed(&owner, domain, &mut budget, &mut check)
                    }
                    (2, false) => {
                        inspect_attached_assignment(&owner, domain, &mut budget, &mut check)
                    }
                    (2, true) => inspect_attached_assignment_detailed(
                        &owner,
                        domain,
                        &mut budget,
                        &mut check,
                    ),
                    (3, false) => inspect_attached_pass(&owner, domain, &mut budget, &mut check),
                    (3, true) => {
                        inspect_attached_pass_detailed(&owner, domain, &mut budget, &mut check)
                    }
                    _ => unreachable!(),
                };
                let expected = site.error(ResourceCause::Bound {
                    used: 0,
                    requested: bytes.len(),
                    limit: 2 * 1024 * 1024,
                });
                assert_eq!(
                    result,
                    Err(if detailed { expected } else { expected.erase() })
                );
            }
        }
    }

    #[test]
    fn detailed_ignore_results_declines_and_control_traces_match_legacy() {
        for (family, bytes, certified) in [
            (0, b" \t# type: ignore[\xff]\n".to_vec(), true),
            (0, b"# type: ignore[coding=\xff]\n".to_vec(), false),
            (1, b"# ordinary\n# type: ignore[\xff]\n".to_vec(), true),
            (
                1,
                [
                    b"# ordinary\n".repeat(63),
                    b"# type: ignore[\xff]\n".to_vec(),
                ]
                .concat(),
                true,
            ),
            (
                1,
                [
                    b"# ordinary\n".repeat(64),
                    b"# type: ignore[\xff]\n".to_vec(),
                ]
                .concat(),
                false,
            ),
            (2, b"x=- 1 # type: ignore[\xff]\n".to_vec(), true),
            (
                2,
                [
                    format!("x={} # type: ignore[", "1".repeat(65)).into_bytes(),
                    b"\xff]\n".to_vec(),
                ]
                .concat(),
                false,
            ),
            (2, b"x=1+2 # type: ignore[\xff]\n".to_vec(), false),
            (3, b"pass # type: ignore[\xff]\n".to_vec(), true),
            (3, b"pass; pass # type: ignore[\xff]\n".to_vec(), false),
        ] {
            let mut parser_check = || false;
            let owner = parse_module_checked(
                &bytes,
                options(),
                ByteParseLimits::default(),
                &mut parser_check,
            )
            .unwrap();
            let run = |detailed, cancel_at, fail_at, typed| {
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
                let result = match (family, detailed) {
                    (0, false) => inspect(&owner, domain, &mut budget, &mut check),
                    (0, true) => inspect_detailed(&owner, domain, &mut budget, &mut check),
                    (1, false) => inspect_comment_sequence(&owner, domain, &mut budget, &mut check),
                    (1, true) => {
                        inspect_comment_sequence_detailed(&owner, domain, &mut budget, &mut check)
                    }
                    (2, false) => {
                        inspect_attached_assignment(&owner, domain, &mut budget, &mut check)
                    }
                    (2, true) => inspect_attached_assignment_detailed(
                        &owner,
                        domain,
                        &mut budget,
                        &mut check,
                    ),
                    (3, false) => inspect_attached_pass(&owner, domain, &mut budget, &mut check),
                    (3, true) => {
                        inspect_attached_pass_detailed(&owner, domain, &mut budget, &mut check)
                    }
                    _ => unreachable!(),
                };
                (result, trace.into_inner())
            };
            let baseline = run(false, 0, 0, false);
            assert_eq!(run(true, 0, 0, false), baseline);
            assert_eq!(
                baseline.0,
                Ok(certified.then_some(failures::Failure {
                    exception: failures::Exception::UnicodeDecodeError,
                    line: 0,
                }))
            );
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
