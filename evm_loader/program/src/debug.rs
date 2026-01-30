#[cfg(target_os = "trezoa")]
#[macro_export]
macro_rules! debug_print {
    ($( $args:expr ),*) => {};
}

#[cfg(all(not(target_os = "trezoa"), feature = "log"))]
#[macro_export]
macro_rules! debug_print {
    ($( $args:expr ),*) => { log::debug!( $( $args ),* ) }
}

#[cfg(all(not(target_os = "trezoa"), not(feature = "log")))]
#[macro_export]
macro_rules! debug_print {
    ($( $args:expr ),*) => {};
}
