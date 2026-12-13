//! Share links under live posts, and the settings that choose where and which.

use app::testing::{set_module_setting, with_module};
use cms_module_pages::models::Page;
use laravel::testing::prelude::*;

fn share_links_off() -> Application {
    with_module("share_links", false).create()
}

#[laravel::test]
async fn share_1_live_posts_get_the_default_networks(app: Application) -> laravel::Result<()> {
    let post = Page::factory().published().post().create().await?;

    app.get(format!("/blog/{}", post.slug))
        .await
        .assert_inertia()
        .equals("sections.share_links.title", post.title.clone())
        .equals(
            "sections.share_links.networks",
            json!(["x", "bluesky", "linkedin", "email", "copy"]),
        );

    Ok(())
}

#[laravel::test]
async fn share_1_pages_get_them_only_when_staff_choose(app: Application) -> laravel::Result<()> {
    let page = Page::factory().published().create().await?;
    let url = format!("/pages/{}", page.slug);

    app.get(&url)
        .await
        .assert_inertia()
        .missing("sections.share_links");

    set_module_setting("share_links", "page", "1").await?;
    set_module_setting("share_links", "x", "0").await?;
    set_module_setting("share_links", "facebook", "1").await?;
    app.get(&url).await.assert_inertia().equals(
        "sections.share_links.networks",
        json!(["bluesky", "linkedin", "facebook", "email", "copy"]),
    );

    Ok(())
}

#[laravel::test(app = share_links_off)]
async fn share_1_switched_off_there_are_none(app: Application) -> laravel::Result<()> {
    let post = Page::factory().published().post().create().await?;

    app.get(format!("/blog/{}", post.slug))
        .await
        .assert_inertia()
        .missing("sections.share_links");

    Ok(())
}
