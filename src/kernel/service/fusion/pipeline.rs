//! In-process fused pipeline helpers (copy / encoding hop reduction).

use crate::integration::mapping::{Map, MappingError};

/// Separated path simulates an extra client encoding materialization hop.
pub fn wire_for_mapping_separated(dto: &[u8]) -> Vec<u8> {
    dto.to_vec()
}

/// Fused path skips the extra encoding hop when mapping↔encoding seam is folded.
pub fn wire_for_mapping_fused(dto: &[u8], fold_encoding_seam: bool) -> Vec<u8> {
    if fold_encoding_seam {
        dto.to_vec()
    } else {
        wire_for_mapping_separated(dto)
    }
}

/// Map with optional extra mapping passes to model separated adapter hops in harnesses.
pub fn map_with_hops<M: Map>(mapping: &M, wire: &[u8], hops: u32) -> Result<Vec<u8>, MappingError> {
    let mut buf = wire.to_vec();
    for _ in 0..hops {
        buf = mapping.map_in(&buf)?;
    }
    Ok(buf)
}

pub fn map_out_with_hops<M: Map>(
    mapping: &M,
    domain: &[u8],
    hops: u32,
) -> Result<Vec<u8>, MappingError> {
    let mut buf = domain.to_vec();
    for _ in 0..hops {
        buf = mapping.map_out(&buf)?;
    }
    Ok(buf)
}

pub fn mapping_hops_for_plan(fold_mapping_encoding: bool, copy_elision: bool) -> u32 {
    if fold_mapping_encoding && copy_elision {
        1
    } else {
        3
    }
}