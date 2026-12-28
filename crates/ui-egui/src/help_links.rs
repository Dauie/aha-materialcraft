//! Where the Help menu's link goes: the source of MaterialCraft, the project this edition is made from

/// Help menu ids and the pages they open
pub(crate) const HELP_LINKS: &[(&str, &str)] = &[("ui.help.originalSource", ORIGINAL_SOURCE)];

/// The one address this edition opens
pub(crate) const ORIGINAL_SOURCE: &str = "https://github.com/storytold/materialcraft";

/// The page a Help menu id opens
pub(crate) fn url(id: &str) -> Option<&'static str> {
    HELP_LINKS.iter().find(|(link, _)| *link == id).map(|(_, url)| *url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_only_link_is_the_original_source() {
        assert_eq!(HELP_LINKS, [("ui.help.originalSource", "https://github.com/storytold/materialcraft")]);
    }
}
