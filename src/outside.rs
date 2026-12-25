//! One switch for everything that reaches outside the program: paper, the network, other
//! programs. Test builds have it off for good, so no test can print, open a window or go online.

/// Printing, printer dialogs, starting programs: never in a test build.
pub fn allowed() -> bool {
    !cfg!(test)
}

/// Printing itself. In a test build only into a simulated printer that is set up for it on purpose.
pub fn print_allowed() -> bool {
    !cfg!(test) || std::env::var_os("MRPP_FAKE_PRINTER").is_some()
}

/// The network: in a test build only for the live tests that are started by hand with
/// `MRPP_LIVE_TESTS=1` (they are `#[ignore]`d as well).
pub fn network_allowed() -> bool {
    !cfg!(test) || std::env::var_os("MRPP_LIVE_TESTS").is_some_and(|v| v == "1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_never_reach_outside() {
        assert!(!allowed());
        assert!(!crate::app::open_path(&std::env::temp_dir()), "no window opens");
        if !network_allowed() {
            let e = crate::update::http::get("https://github.com/", 10, &mut |_, _| {}).unwrap_err();
            assert_eq!(e, crate::outside::OFF);
        }
    }
}

/// Error text of a blocked call (only ever seen in tests).
pub const OFF: &str = "switched off in tests";
