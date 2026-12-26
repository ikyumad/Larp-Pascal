//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Every optimization defaults to ON; set `<FLAG>=0` or `<FLAG>=off` to
//! disable it for A/B testing without rebuilding.

use std::sync::OnceLock;

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = flag_on(std::env::var_os(var).as_deref());
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

/// Whether a flag's value leaves its optimization on: unset, or anything but
/// `0` / `off`. The value is trimmed first: `set LARP_OPT_COPY_BATCH=0 ` in a
/// `.cmd` keeps the space, and the switch must still turn the path off.
fn flag_on(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .map(str::trim)
        .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"))
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn copy_fast() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_COPY_FAST", "copy queue lists recorded by a thread of their own")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_COPY_BATCH", "copy-upload batching & coalescing")
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_VIEW_MIRROR", "descriptor view mirror fast path")
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_LIST_REUSE", "command-list reset/recycle fast path")
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

/// Whether to install the title's native fence wait detour on supported builds.
pub fn opt_fence_wait() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_FENCE_WAIT", "title fence wait")
}

#[inline]
pub(crate) fn opt_skip_untouched_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_SKIP_UNTOUCHED_LISTS",
        "skip submitting untouched title command lists",
    )
}

#[inline]
pub(crate) fn opt_coalesce_layer_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_COALESCE_LAYER_LISTS",
        "coalesce graphics-queue layer upload lists into the submission ExecuteCommandLists",
    )
}

/// Whether `t<SLOT_SHIFTS>` (the raw view shifts by view heap slot) is bound
/// as a one-view table and not as a root SRV. NVIDIA's driver reads a load
/// through a table once for the whole draw where its address is the same for
/// every lane, and does not do so through a root SRV; every raw load whose
/// offset takes a shift then runs again for each lane too. On a GTX 1060 a
/// synthetic chain of such loads took 2.04 ms with the root SRV and 0.16 ms
/// with the table. The bytes read are the same.
#[inline]
pub(crate) fn shifts_table() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_SHIFTS_TABLE", "raw view shifts read through a descriptor table")
}

/// Whether the shader-resource view `t<slot>` of ours is a one-view table in
/// the host root signatures, and not a root descriptor.
#[inline]
pub(crate) fn srv_tabled(slot: u8) -> bool {
    slot == larp_shader::emit::SLOT_TABLES || (slot == larp_shader::emit::SLOT_SHIFTS && shifts_table())
}

#[inline]
pub(crate) fn opt_merge_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_MERGE_LISTS",
        "lazy cut/end-at-write and deferred light-list coalescing",
    )
}

/// Whether a texture view with no host copy is asked once a list and not at
/// every bind (`crate::draw`'s `readable`).
#[inline]
pub(crate) fn no_copy_steady() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_NO_COPY_STEADY", "texture views with no host copy asked once a list")
}

/// `LARP_EXPOSURE_LOG=1`: the title's exposure values, read where its CPU
/// reads them, are logged (`crate::copyback`). Not an optimization: off
/// unless set.
#[inline]
pub(crate) fn exposure_log() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = larp_core::switch::on("LARP_EXPOSURE_LOG");
        if on {
            tracing::info!("exposure log: on (LARP_EXPOSURE_LOG)");
        }
        on
    })
}

#[cfg(test)]
mod tests {
    use super::flag_on;
    use std::ffi::OsStr;

    #[test]
    fn unset_or_other_values_leave_the_optimization_on() {
        assert!(flag_on(None));
        assert!(flag_on(Some(OsStr::new("1"))));
        assert!(flag_on(Some(OsStr::new("on"))));
        assert!(flag_on(Some(OsStr::new(""))));
    }

    #[test]
    fn zero_or_off_turn_it_off_even_with_spaces() {
        for v in ["0", "off", "OFF", "Off", "0 ", " 0", "off ", "\t0\r\n"] {
            assert!(
                !flag_on(Some(OsStr::new(v))),
                "{v:?} should turn the flag off"
            );
        }
    }
}
