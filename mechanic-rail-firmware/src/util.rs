use core::{
    ops::{Deref, DerefMut},
    pin::Pin,
    task::{Context, Poll},
};

#[macro_export]
macro_rules! ok_or {
    ($src:expr; $e:ident => $handle:expr) => {
        match $src {
            Ok(ok) => ok,
            Err($e) => $handle,
        }
    };
}

#[macro_export]
macro_rules! let_static {
    (unsafe $name:ident: $typ:ty = $val:expr) => {
        let $name: &'static mut $typ = unsafe {
            static mut TMP: ::core::mem::MaybeUninit<$typ> = ::core::mem::MaybeUninit::uninit();
            TMP.write($val)
        };
    };
}

pub struct AssertSendSync<T>(T);

impl<T> AssertSendSync<T> {
    pub unsafe fn new(value: T) -> Self {
        Self(value)
    }
}

unsafe impl<T> Send for AssertSendSync<T> {}
unsafe impl<T> Sync for AssertSendSync<T> {}

impl<T: Future> Future for AssertSendSync<T> {
    type Output = T::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // SAFETY: mapping fields
        unsafe { self.map_unchecked_mut(|x| &mut x.0) }.poll(cx)
    }
}

impl<T> Deref for AssertSendSync<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for AssertSendSync<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
