//! Positional postcard compatibility with saves made before the B shifter
//! latch was persisted. Emu198x can carry the latch in its versioned tail.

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
