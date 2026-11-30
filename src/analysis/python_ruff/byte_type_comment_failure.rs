//! Closed negative certificate for one raw-byte attached assignment comment.
//!
//! CPython 3.12.11 Grammar/python.gram consumes this assignment's TYPE_COMMENT
//! through NEW_TYPE_COMMENT. `_PyPegen_new_type_comment` strictly decodes UTF-8;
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
    let Some(witness) = prove_simple_assignment_comment(owner, domain, budget, check)? else {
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

pub(super) fn prove_simple_assignment_comment<'owner, 'src, 'check>(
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
    if tokens.len() != 5
        || tokens[0].kind() != TokenKind::Name
        || tokens[1].kind() != TokenKind::Equal
        || tokens[2].kind() != TokenKind::Int
        || tokens[3].kind() != TokenKind::Comment
        || tokens[4].kind() != TokenKind::Newline
        || tokens[0].start().to_usize() != 0
    {
        return Ok(None);
    }
    let bytes = owner.original_bytes();
    if bytes.len() > 2 * 1024 * 1024 {
        return Err(failures::Error::ResourceLimit);
    }
    // Conservative cumulative compatibility-working charge, before any linear
    // scan; no allocation, payload copy, retained batch state or later refund.
    budget(
        bytes
            .len()
            .checked_add(std::mem::size_of::<SimpleAssignmentComment<'_, '_, '_>>())
            .ok_or(failures::Error::ResourceLimit)?,
    )?;
    let name_end = tokens[0].end().to_usize();
    let equal_start = tokens[1].start().to_usize();
    let equal_end = tokens[1].end().to_usize();
    let int_start = tokens[2].start().to_usize();
    let int_end = tokens[2].end().to_usize();
    let comment_start = tokens[3].start().to_usize();
    let comment_end = tokens[3].end().to_usize();
    if !(0 < name_end
        && name_end <= equal_start
        && equal_start < equal_end
        && equal_end <= int_start
        && int_start < int_end
        && int_end <= comment_start
        && comment_start < comment_end
        && comment_end <= bytes.len())
        || &bytes[equal_start..equal_end] != b"="
        || !(1..=64).contains(&(int_end - int_start))
        || tokens[4].start().to_usize() != comment_end
        || tokens[4].end().to_usize() != bytes.len()
        || !matches!(&bytes[comment_end..], b"" | b"\n" | b"\r" | b"\r\n")
    {
        return Ok(None);
    }
    // Cover every raw byte, including opaque payload: no NUL or hidden physical
    // line, join, indentation, non-ASCII identifier or unrecorded punctuation.
    for (chunk_index, chunk) in bytes.chunks(256).enumerate() {
        tick(check)?;
        for (offset, &byte) in chunk.iter().enumerate() {
            let at = chunk_index * 256 + offset;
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
                || (equal_end..int_start).contains(&at)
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
        comment_range: tokens[3].range(),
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
