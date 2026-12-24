//! `thread_local!` of this crate, with the reads that list recording makes
//! some tens of thousands of a frame kept off a counter all threads share.
//!
//! On `windows-gnu` the standard library keeps a thread local behind a key
//! of Windows, and every access first calls its `guard::enable`, which adds
//! to and takes from one counter of the process with locked instructions.
//! Five recording threads take that cache line from each other: an access
//! costs 15 ns on one thread and about 150 ns on five (Ryzen 5 3600), and
//! was some 5% of the time of each recording thread.
//!
//! The macro here shadows the standard one in the whole crate. The value
//! stays the standard library's, which makes it at first use and drops it at
//! the thread's end, as before; a second key of our own holds its address,
//! and an access reads that alone. `LARP_FAST_TLS=0` leaves the second key
//! out: every access is the standard one.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::{AccessError, LocalKey};

use windows_sys::Win32::System::Threading::{TLS_OUT_OF_INDEXES, TlsAlloc, TlsFree, TlsGetValue, TlsSetValue};

/// No key made yet (what `TlsAlloc` returns when it has none left).
pub(crate) const NO_KEY: u32 = TLS_OUT_OF_INDEXES;

/// Whether the address is kept (`LARP_FAST_TLS`, default on). Logs nothing:
/// it is asked inside a thread local's first use.
pub(crate) fn fast() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("LARP_FAST_TLS")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
    })
}

/// The value as the standard thread local holds it.
pub(crate) struct Held<T> {
    key: &'static AtomicU32,
    value: T,
}

impl<T> Held<T> {
    pub(crate) fn new(key: &'static AtomicU32, value: T) -> Self {
        Held { key, value }
    }
}

impl<T> Drop for Held<T> {
    /// The thread ends: its address goes before the value does, so that a
    /// later access meets the standard library's answer for a value gone.
    fn drop(&mut self) {
        let key = self.key.load(Ordering::Relaxed);
        if key != NO_KEY {
            // SAFETY: a key `key_of` made, never freed.
            unsafe { TlsSetValue(key, std::ptr::null()) };
        }
    }
}

/// The key of `at`, made at its first use; `NO_KEY` when Windows has none left.
fn key_of(at: &AtomicU32) -> u32 {
    let had = at.load(Ordering::Relaxed);
    if had != NO_KEY {
        return had;
    }
    // SAFETY: no arguments; a key another thread made first is kept and ours,
    // which nobody has seen, freed.
    unsafe {
        let made = TlsAlloc();
        if made == NO_KEY {
            return NO_KEY;
        }
        match at.compare_exchange(NO_KEY, made, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => made,
            Err(theirs) => {
                TlsFree(made);
                theirs
            }
        }
    }
}

/// What the macro makes: [`LocalKey`]'s methods that this crate uses.
pub(crate) struct Key<T: 'static> {
    key: &'static AtomicU32,
    held: &'static LocalKey<Held<T>>,
}

impl<T: 'static> Key<T> {
    pub(crate) const fn new(key: &'static AtomicU32, held: &'static LocalKey<Held<T>>) -> Self {
        Key { key, held }
    }

    #[inline(always)]
    pub(crate) fn try_with<R>(&'static self, f: impl FnOnce(&T) -> R) -> Result<R, AccessError> {
        let key = self.key.load(Ordering::Relaxed);
        if key != NO_KEY {
            // SAFETY: a key `key_of` made. What it holds for this thread is
            // null or the address of this thread's value, which does not move
            // and which `Held::drop` takes away before the value goes.
            if let Some(value) = unsafe { TlsGetValue(key).cast::<T>().as_ref() } {
                return Ok(f(value));
            }
        }
        self.first(f)
    }

    #[cold]
    #[inline(never)]
    fn first<R>(&'static self, f: impl FnOnce(&T) -> R) -> Result<R, AccessError> {
        self.held.try_with(|held| {
            if fast() {
                let key = key_of(self.key);
                if key != NO_KEY {
                    // SAFETY: the key is ours; see `try_with` for the address.
                    unsafe { TlsSetValue(key, (&raw const held.value).cast()) };
                }
            }
            f(&held.value)
        })
    }

    #[inline(always)]
    pub(crate) fn with<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
        self.try_with(f).expect("a thread local used while or after its thread drops it")
    }
}

#[allow(dead_code)]
impl<T: 'static> Key<std::cell::Cell<T>> {
    #[inline(always)]
    pub(crate) fn get(&'static self) -> T
    where
        T: Copy,
    {
        self.with(|c| c.get())
    }

    #[inline(always)]
    pub(crate) fn set(&'static self, value: T) {
        self.with(|c| c.set(value));
    }

    #[inline(always)]
    pub(crate) fn take(&'static self) -> T
    where
        T: Default,
    {
        self.with(|c| c.take())
    }

    #[inline(always)]
    pub(crate) fn replace(&'static self, value: T) -> T {
        self.with(|c| c.replace(value))
    }
}

#[allow(dead_code)]
impl<T: 'static> Key<std::cell::RefCell<T>> {
    #[inline(always)]
    pub(crate) fn with_borrow<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
        self.with(|c| f(&c.borrow()))
    }

    #[inline(always)]
    pub(crate) fn with_borrow_mut<R>(&'static self, f: impl FnOnce(&mut T) -> R) -> R {
        self.with(|c| f(&mut c.borrow_mut()))
    }

    #[inline(always)]
    pub(crate) fn set(&'static self, value: T) {
        self.with(|c| *c.borrow_mut() = value);
    }

    #[inline(always)]
    pub(crate) fn take(&'static self) -> T
    where
        T: Default,
    {
        self.with(|c| c.take())
    }

    #[inline(always)]
    pub(crate) fn replace(&'static self, value: T) -> T {
        self.with(|c| c.replace(value))
    }
}

/// The standard `thread_local!`, its values read by [`Key`]. (`const { }`
/// initialisers are taken and run at the first use, as the others are.)
macro_rules! thread_local {
    () => {};
    ($(#[$a:meta])* $v:vis static $n:ident: $t:ty = const $init:block $(; $($rest:tt)*)?) => {
        thread_local!(@one $(#[$a])* $v $n, $t, const $init);
        $(thread_local!($($rest)*);)?
    };
    ($(#[$a:meta])* $v:vis static $n:ident: $t:ty = $init:expr $(; $($rest:tt)*)?) => {
        thread_local!(@one $(#[$a])* $v $n, $t, $init);
        $(thread_local!($($rest)*);)?
    };
    (@one $(#[$a:meta])* $v:vis $n:ident, $t:ty, $($init:tt)*) => {
        $(#[$a])*
        $v static $n: $crate::tls::Key<$t> = {
            static KEY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new($crate::tls::NO_KEY);
            std::thread_local! {
                static HELD: $crate::tls::Held<$t> = $crate::tls::Held::new(&KEY, $($init)*);
            }
            $crate::tls::Key::new(&KEY, &HELD)
        };
    };
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static DROPS: AtomicUsize = AtomicUsize::new(0);
    struct Counted(u32);
    impl Drop for Counted {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
            // Its own thread local is gone by now, for the standard one too.
            assert!(OWNED.try_with(|_| ()).is_err());
        }
    }

    thread_local! {
        static PLAIN: Cell<u32> = const { Cell::new(7) };
        /// With a doc comment, and a lazy value.
        static LIST: RefCell<Vec<u32>> = RefCell::new(vec![1, 2]);
        static OWNED: Counted = Counted(5);
    }

    #[test]
    fn each_thread_has_its_own_value_and_keeps_it() {
        PLAIN.set(1);
        LIST.with_borrow_mut(|l| l.push(3));
        std::thread::scope(|s| {
            for i in 0..8 {
                s.spawn(move || {
                    assert_eq!(PLAIN.get(), 7);
                    PLAIN.set(100 + i);
                    LIST.with(|l| l.borrow_mut().push(i));
                    for _ in 0..1000 {
                        assert_eq!(PLAIN.get(), 100 + i);
                        LIST.with_borrow(|l| assert_eq!(l[..], [1, 2, i]));
                    }
                });
            }
        });
        assert_eq!(PLAIN.replace(9), 1);
        assert_eq!(LIST.take(), [1, 2, 3]);
    }

    #[test]
    fn a_thread_drops_its_value_once_at_its_end() {
        let before = DROPS.load(Ordering::SeqCst);
        for _ in 0..4 {
            std::thread::spawn(|| {
                assert_eq!(OWNED.with(|o| o.0), 5);
                assert_eq!(OWNED.with(|o| o.0), 5);
            })
            .join()
            .expect("the drop found its value gone, as it must");
        }
        assert_eq!(DROPS.load(Ordering::SeqCst) - before, 4);
    }
}
