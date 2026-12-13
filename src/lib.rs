//! Share links under live posts (and pages, if staff choose): plain links to each network's own
//! share page, so no third-party script loads and the content security policy stays as it is.
//! Staff pick the content types and networks under Admin → Settings → Share links.
//! Off with `SHARE_LINKS_ENABLED=false`, removed with `npm run module:remove share_links`.

use laravel::config::{Config, Section};
use serde_json::json;

use cms_kernel::modules::{Extensions, Module, SectionFuture, Setting, settings};
use cms_module_pages::hooks::PageHooks;
use cms_module_pages::models::Page;
use cms_module_pages::support::content_types;

pub static MODULE: ShareLinks = ShareLinks;

pub struct ShareLinks;

/// The networks, in the order they're shown; `PageSection.vue` knows each one's share address.
pub const NETWORKS: &[&str] = &["x", "bluesky", "linkedin", "facebook", "email", "copy"];

const SETTINGS: &[Setting] = &[
    Setting::toggle("post", "On posts").default("1"),
    Setting::toggle("page", "On pages"),
    Setting::toggle("x", "X").default("1"),
    Setting::toggle("bluesky", "Bluesky").default("1"),
    Setting::toggle("linkedin", "LinkedIn").default("1"),
    Setting::toggle("facebook", "Facebook"),
    Setting::toggle("email", "Email").default("1"),
    Setting::toggle("copy", "Copy link").default("1"),
];

#[derive(Debug, Clone, Section)]
pub struct ShareLinksConfig {
    #[env("SHARE_LINKS_ENABLED", default = true)]
    pub enabled: bool,
}

impl Module for ShareLinks {
    fn name(&self) -> &'static str {
        "share_links"
    }

    fn enabled(&self, config: &Config) -> bool {
        config.section::<ShareLinksConfig>().enabled
    }

    fn extend(&'static self, extensions: &mut Extensions) {
        extensions.add::<dyn PageHooks>(self);
    }

    fn settings(&self) -> &'static [Setting] {
        SETTINGS
    }
}

impl PageHooks for ShareLinks {
    fn page_section<'a>(&'a self, page: &'a Page) -> SectionFuture<'a> {
        Box::pin(async move {
            if !page.is_live() {
                return Ok(None);
            }
            let settings = settings::of("share_links".to_owned()).await?;
            let kind = content_types::of(page).key;
            if !matches!(kind, "post" | "page") || !settings.toggle(kind) {
                return Ok(None);
            }
            let networks: Vec<&str> = NETWORKS
                .iter()
                .copied()
                .filter(|network| settings.toggle(network))
                .collect();
            if networks.is_empty() {
                return Ok(None);
            }
            Ok(Some(json!({ "title": page.title, "networks": networks })))
        })
    }
}
