//! The two lazily shared cells `CubeCode` needs, with or without `std`.
//!
//! With `std` they are thread-safe (`OnceLock`, `Mutex`), so a code can be shared between threads.
//! Without it they are `core::cell` types: the code is then not `Sync`, and threads (if any)
//! should pass their own `RmScratch`.

#[cfg(feature = "std")]
mod imp {
    use core::ops::DerefMut;

    /// A value computed on first use.
    pub(crate) type Once<T> = std::sync::OnceLock<T>;

    /// A value lent out mutably to one caller at a time.
    #[derive(Debug, Default)]
    pub(crate) struct Shared<T>(std::sync::Mutex<T>);

    impl<T> Shared<T> {
        pub(crate) fn new(value: T) -> Self {
            Self(std::sync::Mutex::new(value))
        }

        /// A panic while the value was lent out leaves only scratch space behind, so a
        /// poisoned lock is still usable.
        pub(crate) fn lock(&self) -> impl DerefMut<Target = T> + '_ {
            self.0.lock().unwrap_or_else(|e| e.into_inner())
        }
    }
}

#[cfg(not(feature = "std"))]
mod imp {
    use core::ops::DerefMut;

    /// A value computed on first use.
    pub(crate) type Once<T> = core::cell::OnceCell<T>;

    /// A value lent out mutably to one caller at a time.
    #[derive(Debug, Default)]
    pub(crate) struct Shared<T>(core::cell::RefCell<T>);

    impl<T> Shared<T> {
        pub(crate) fn new(value: T) -> Self {
            Self(core::cell::RefCell::new(value))
        }

        pub(crate) fn lock(&self) -> impl DerefMut<Target = T> + '_ {
            self.0.borrow_mut()
        }
    }
}

pub(crate) use imp::{Once, Shared};
