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
