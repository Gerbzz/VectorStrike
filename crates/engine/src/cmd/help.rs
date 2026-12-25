//! Help → community and project links (VectorStrike community, PWDS website, this app's page and
//! its GitHub repository). The commands return the URL; the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

/// The app's id in PWDS Strike Suite and GitHub.
pub const APP_ID: &str = "vectorstrike";
pub const DISCORD_URL: &str = "https://github.com/Gerbzz/VectorStrike/discussions";
pub const WEBSITE_URL: &str = "https://prowebdevsolutions.com";

/// This app's home page.
pub fn app_page_url() -> String {
    "https://github.com/Gerbzz/VectorStrike".to_string()
}

/// This app's source repository.
pub fn github_url() -> String {
    "https://github.com/Gerbzz/VectorStrike".to_string()
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.discord", "VectorStrike Community", ["Help"], None, "{} → {url} VectorStrike community discussions", always, |_, _| url(DISCORD_URL.into())),
        cmd!(query "help.website", "PWDS Website", ["Help"], None, "{} → {url}", always, |_, _| url(WEBSITE_URL.into())),
        cmd!(query "help.appPage", "VectorStrike Home", ["Help"], None, "{} → {url} this app's page", always, |_, _| url(app_page_url())),
        cmd!(query "help.github", "VectorStrike on GitHub", ["Help"], None, "{} → {url} source code, issues and releases", always, |_, _| url(github_url())),
        cmd!(query "help.links", "Links", [], None, "{} → {discord, website, appPage, github}", always, |_, _| {
            Ok(json!({ "discord": DISCORD_URL, "website": WEBSITE_URL, "appPage": app_page_url(), "github": github_url() }))
        }),
    ]
}

fn url(u: String) -> Result<Value> {
    Ok(json!({ "url": u }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        assert_eq!(s.execute("help.discord", &json!({})).unwrap()["url"], "https://github.com/Gerbzz/VectorStrike/discussions");
        assert_eq!(s.execute("help.appPage", &json!({})).unwrap()["url"], "https://github.com/Gerbzz/VectorStrike");
        assert_eq!(s.execute("help.github", &json!({})).unwrap()["url"], "https://github.com/Gerbzz/VectorStrike");
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["website"], "https://prowebdevsolutions.com");
    }
}
