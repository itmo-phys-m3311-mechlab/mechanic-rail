#[macro_export]
macro_rules! ok_or {
    ($src:expr; $e:ident => $handle:expr) => {
        match $src {
            Ok(ok) => ok,
            Err($e) => $handle,
        }
    };
}
