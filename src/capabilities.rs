// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Julian A. Loy.
//! What this crate can do, as data (Y5 A1). The README table is generated from it;
//! `tests/capabilities.rs` fails when the two drift apart.

use atlas_fs_core::capability::{Capabilities, Cell, Feature as F, Kind, Level as L};

const DC42_READ: &[Cell] = &[Cell::new(F::Browse, L::Implemented)];

const DC42_WRITE: &[Cell] = &[];

/// What this crate reads and writes, per feature, and how each is known.
pub const CAPABILITIES: &[Capabilities] =
    &[
        Capabilities::new("dc42", "DiskCopy 4.2", Kind::Image, DC42_READ, DC42_WRITE)
            .crate_name("atlas-dc42"),
    ];
