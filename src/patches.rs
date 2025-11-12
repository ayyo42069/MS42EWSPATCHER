//! This module defines the data structures for patches and contains the hardcoded patch data for each supported firmware version.

use std::collections::HashMap;
use lazy_static::lazy_static;

/// Represents a single modification in the binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patch {
    pub name: &'static str,
    pub offset: usize,
    pub original: Vec<u8>,
    pub patched: Vec<u8>,
}

/// Represents a complete set of patches for a specific firmware version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchSet {
    pub version_string: &'static str,
    pub hardware_variant: Option<&'static str>,
    pub patches: Vec<Patch>,
}

/// Returns a list of all supported patch sets.
pub fn get_all_patch_sets() -> Vec<PatchSet> {
    vec![
        PatchSet {
            version_string: "ca0110AD",
            hardware_variant: None,
            patches: vec![
                Patch {
                    name: "EWS Bypass",
                    offset: 0x26A0C,
                    original: vec![0x88, 0x90, 0x88, 0x60, 0x8A, 0x0D, 0x02, 0x80, 0xEA, 0x00],
                    patched: vec![0xDA, 0x07, 0x68, 0x28, 0x8E, 0x0D, 0xBE, 0x0D, 0xDB, 0x00],
                },
            ],
        },
        PatchSet {
            version_string: "ca0110C6",
            hardware_variant: None,
            patches: vec![
                Patch {
                    name: "EWS Bypass",
                    offset: 0x283BA,
                    original: vec![0x88, 0x90, 0x88, 0x60, 0x8A, 0x0E, 0x02, 0xF0, 0xEA, 0x00],
                    patched: vec![0xDA, 0x07, 0xC8, 0x59, 0xFE, 0x0E, 0x2E, 0x0F, 0xDB, 0x00],
                },
            ],
        },
        PatchSet {
            version_string: "ca0110C7",
            hardware_variant: None,
            patches: vec![
                Patch {
                    name: "EWS Bypass",
                    offset: 0x283BA,
                    original: vec![0x88, 0x90, 0x88, 0x60, 0x8A, 0x0E, 0x02, 0xF0, 0xEA, 0x00],
                    patched: vec![0xDA, 0x07, 0xC8, 0x59, 0xFE, 0x0E, 0x2E, 0x0F, 0xDB, 0x00],
                },
            ],
        },
        PatchSet {
            version_string: "ca0110CA",
            hardware_variant: None,
            patches: vec![
                Patch {
                    name: "EWS Bypass",
                    offset: 0x283BA,
                    original: vec![0x88, 0x90, 0x88, 0x60, 0x8A, 0x0F, 0x02, 0x10, 0xEA, 0x00],
                    patched: vec![0xDA, 0x07, 0x9C, 0x5A, 0x1E, 0x0F, 0x4E, 0x0F, 0xDB, 0x00],
                },
            ],
        },
    ]
}

// A lazily-initialized HashMap for quick lookups of patch sets by version string.
lazy_static! {
    pub static ref PATCH_SETS_MAP: HashMap<(&'static str, Option<&'static str>), PatchSet> = {
        let mut m = HashMap::new();
        for patch_set in get_all_patch_sets() {
            m.insert((patch_set.version_string, patch_set.hardware_variant), patch_set);
        }
        m
    };
}
