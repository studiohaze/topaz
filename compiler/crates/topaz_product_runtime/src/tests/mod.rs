//! Product-runtime tests for admission, execution, and export calls.
//! Compact-program builders remain test-only and feed the same decoder used by
//! installed compiler products.

use super::*;
use crate::diagnostic::*;
use crate::program::{decode_compact::*, model::*, validate::*};
use crate::runtime::{environment::*, machine::*, model::*};
use crate::wire::*;

mod admission;
mod assignments;
mod execution;
mod export;
mod operators;
mod value_display;

pub(super) fn compact_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

pub(super) fn compact_string(bytes: &mut Vec<u8>, value: &str) {
    compact_u32(
        bytes,
        u32::try_from(value.len()).expect("test string length fits u32"),
    );
    bytes.extend_from_slice(value.as_bytes());
}

pub(super) fn operation(kind: &str, detail: &str) -> Operation {
    Operation {
        id: format!("test:{kind}:{detail}"),
        module: "test".to_string(),
        source_ordinal: 0,
        lo: 0,
        hi: 1,
        kind: kind.to_string(),
        detail: detail.to_string(),
        literal_encoding: topaz_value::IrLiteralEncoding::LegacySource,
        operands: Vec::new(),
        operand_labels: Vec::new(),
        semantic_type: String::new(),
        pattern_type: None,
        reference_identity: String::new(),
        binding_name: String::new(),
        declaration_identity: String::new(),
        control_target: String::new(),
        call_target: String::new(),
        call_callee_kind: String::new(),
        call_method: String::new(),
        call_optional: false,
        call_shadow_first: false,
        call_stage_method: String::new(),
        call_arguments: Vec::new(),
        call_type_arguments: Vec::new(),
        call_evaluations: Vec::new(),
    }
}
