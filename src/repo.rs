//! Where this build is published and updated from.
//!
//! This is a fork. The updater must read the fork's releases and never
//! upstream's: an in-app update from upstream would replace the localised
//! build with one that lacks this fork's Chinese application names, and the
//! interface would silently fall back to upstream's wording.

/// GitHub owner of the release channel.
pub const OWNER: &str = "TTLLSSFF";
/// Repository name of the release channel.
pub const NAME: &str = "Throttle";
/// Web URL used by the Help menu, the issue tracker and the release page.
pub const URL: &str = "https://github.com/TTLLSSFF/Throttle";

/// The releases/latest endpoint the update check polls.
///
/// Built from OWNER and NAME so the feed and the links can never point at
/// different repositories.
pub fn latest_release_api() -> String {
    format!("https://api.github.com/repos/{OWNER}/{NAME}/releases/latest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_channel_is_this_fork() {
        assert_eq!(URL, "https://github.com/TTLLSSFF/Throttle");
        assert_eq!(
            latest_release_api(),
            "https://api.github.com/repos/TTLLSSFF/Throttle/releases/latest"
        );
    }

    #[test]
    fn the_feed_never_points_at_upstream() {
        // Updating from upstream would drop the Chinese interface and the
        // application-name dictionary this fork adds.
        assert!(!latest_release_api().contains("FrancescoCoding"));
        assert!(!URL.contains("FrancescoCoding"));
    }
}
