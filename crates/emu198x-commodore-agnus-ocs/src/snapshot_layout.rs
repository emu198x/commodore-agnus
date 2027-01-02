//! Positional postcard compatibility with saves made before the B shifter
//! latch was persisted. That layout also leaves out everything added since,
//! so Emu198x can carry each addition in its versioned tail.

use std::cell::Cell;

thread_local! {
    static BEFORE_B_SHIFT_LATCH: Cell<bool> = const { Cell::new(false) };
}

struct Scope(bool);

impl Drop for Scope {
    fn drop(&mut self) {
        BEFORE_B_SHIFT_LATCH.with(|flag| flag.set(self.0));
    }
}

/// Run `f` with the postcard chip layout from before the B shifter latch.
pub fn with_layout_before_b_shift_latch<R>(f: impl FnOnce() -> R) -> R {
    let _scope = Scope(BEFORE_B_SHIFT_LATCH.with(|flag| flag.replace(true)));
    f()
}

pub(crate) mod b_shift_latch {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) fn serialize<S: Serializer>(
        latch: &Option<(u16, u16)>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            serializer.serialize_unit()
        } else {
            latch.serialize(serializer)
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<(u16, u16)>, D::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            Ok(None)
        } else {
            Option::<(u16, u16)>::deserialize(deserializer)
        }
    }
}

pub(crate) mod sprite_enable_history {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) fn serialize<S: Serializer>(
        history: &[bool; 2],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            serializer.serialize_unit()
        } else {
            history.serialize(serializer)
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<[bool; 2], D::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            Ok([false; 2])
        } else {
            <[bool; 2]>::deserialize(deserializer)
        }
    }
}

pub(crate) mod blitter_d_hold {
    use serde::{Deserialize, Deserializer, Serializer};

    pub(crate) fn serialize<S: Serializer>(word: &u16, serializer: S) -> Result<S::Ok, S::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            serializer.serialize_unit()
        } else {
            serializer.serialize_u16(*word)
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            Ok(0)
        } else {
            u16::deserialize(deserializer)
        }
    }
}

pub(crate) mod display_gate_delay {
    use crate::ddf::GateDelay;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub(crate) fn serialize<S: Serializer>(
        delay: &GateDelay,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            serializer.serialize_unit()
        } else {
            serializer.serialize_u8(delay.to_bits())
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<GateDelay, D::Error> {
        if super::BEFORE_B_SHIFT_LATCH.with(std::cell::Cell::get) {
            return Ok(GateDelay::default());
        }
        GateDelay::from_bits(u8::deserialize(deserializer)?)
            .ok_or_else(|| D::Error::custom("invalid saved display gate delay"))
    }
}
