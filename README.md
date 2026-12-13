# share_links

A module for [laravel-rust-cms](https://github.com/michael-trinity/laravel-rust-cms): share links under posts and pages.

X, Bluesky, LinkedIn, Facebook, email and copy link, as plain links to each network's own share page. No third-party script loads, so the content security policy stays as it is and nothing tracks visitors until they click.

Staff choose the content types (posts by default) and the networks under Admin → Settings → Share links.

```shell
npm run module:add github:michael-trinity/cms-share-links
```

Version 2 is for CMS 2.0 and later. On CMS 1.x, add version 1: `npm run module:add github:michael-trinity/cms-share-links#v1.0.0`.

`SHARE_LINKS_ENABLED=false` switches it off.
