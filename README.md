# me.bibazavr.fyi

Portfolio of Kirill Lebedev (Bibazavr), in two views built from one content file:

- `/` is the interactive skate plaza (Bevy, WASM). Small or low-end devices are sent to the classic page; `/?play` skips that check.
- `/classic/` (EN) and `/classic/ru/` (RU) are the plain HTML résumé: fast, accessible and crawlable.

## Layout

| Path | What it is |
|---|---|
| `content/portfolio.ron` | Everything a visitor reads, in EN and RU. Edit content here only. |
| `crates/content` | Serde model for `portfolio.ron`, shared by both views. Its tests check the file parses. |
| `crates/plaza` | The Bevy plaza. `index.html` there is only a dev page for `trunk serve`. |
| `crates/plaza/assets/models` | Models from Kenney's Mini Skate pack (CC0), with the palette texture recoloured to the studio purple. They're embedded in the WASM. |
| `crates/classic` | Generates the classic page, the plaza's shell page at `/`, 404, sitemap and robots.txt, and prints the CV. |
| `static/` | Copied to the site root as-is: CNAME, favicon, CV, images. |
| `build.sh` | Builds everything into `dist/`; CI runs the same steps. |
| `.github/workflows/deploy.yml` | Builds both plaza renderers in parallel, then the site, and deploys to GitHub Pages. |

## How `/` loads the plaza

Bevy picks its renderer at compile time, so the plaza is built twice: `dist/plaza/webgl2/` and
`dist/plaza/webgpu/`. The shell page checks the device, uses the WebGPU build when the browser has
WebGPU, and falls back to WebGL2 if WebGPU fails while starting. `?renderer=webgl2` or
`?renderer=webgpu` forces one, and `?lang=ru` forces the language.

## Words, pads and cards

The plaza writes about itself in the world, short and in the visitor's language: the name in solid
letters the skater can knock over, titles and dates painted on the ground, boards at the spots.
`crates/plaza/src/spots.rs` places them next to the props they belong to and `signs.rs` writes
them, again whenever the page's language toggle calls the WASM export `set_lang`. The text is
meshed from Rubik Bold (SIL OFL) with `meshtext`. The font file has its overlapping contours
removed and is cut down to Latin and Cyrillic by `scripts/clean-font.py`; a test checks that every
character in `portfolio.ron` has a glyph.

Links sit on purple pads. While the skater is on one, Bevy offers the link through
`window.plazaBridge` and the page shows it as a button that Enter (or a tap) opens.

Each spot is also a trigger zone. Bevy reports the spot the skater is in, and the page shows that
spot's panel: plain HTML generated from `portfolio.ron` (`crates/classic/templates/panels.html`),
in both languages, announced to screen readers and shown to keyboard users who Tab into it. The
career stops have more to say than fits on a table, so their panels float as a card over the
table, at the point Bevy projects to the screen as the camera moves. They sit in a row on the pump
track, so a card only opens once the skater slows down on its table; riding past, the table tops
say what and when.

The skills are written out in full on the ground in front of the skill shop, in balanced columns
laid out once for whichever language needs more room (`crates/plaza/src/skill_list.rs`). Slowing
down on them brings the camera round to look straight down, close enough to read, following the
skater across. Spot and panel names come from `content::Spot`, so both sides agree. The touch stick is HTML too and passes its
position to Bevy through the WASM export `set_stick`.

## Live stats

`content/stats.json` holds GitHub stars, forks and language for the `open_source` repos and
LeetCode solved counts (plus contest rating, once there is one). `scripts/update-stats.mjs`
(Node, no dependencies) refreshes it; `.github/workflows/stats.yml` runs it once a month and on demand,
commits only when the numbers changed, and then calls the deploy workflow, since pushes made with
`GITHUB_TOKEN` don't trigger other workflows. A failed fetch keeps the previous numbers. The script
only reads `portfolio.ron`. Both views show whatever stats are there and leave out the rest.

```bash
node scripts/update-stats.mjs
```

## Skating

WASD or arrows to skate and Space to ollie; on touch screens, the stick and the ollie button.
The skater turns forward to kick-push up to top speed, coasts a little, and pushes again; on
narrow screens the camera trails farther back, and it comes in front of walls rather than lose the
skater behind them. Unseen fences above the edge ledges keep an ollie from leaving the plaza.
The board rolls up ramps and back down fakie, gets air out of the halfpipe (turning around in the
air), and locks onto a rail when it comes down on one; from the side, the rails stop it. Ollies,
airs, gaps and grinds score points.

The career line is a pump track (`crates/plaza/src/pump_track.rs`): a loop at the north end of
the plaza, which is ten metres deeper than it is wide to fit it, generated as one mesh. A table per
job or project runs round it, oldest first: east along the south straight, round a banked berm and
back west along the north one, with a pair of rollers in any slot left over. On it, holding forward
pumps instead of pushing: speed comes from riding down the far side of each table and roller. The
board keeps to the surface over the tables' edges, and a rider who lets go of the steering is
carried round the loop.
Sound is synthesised in the page with Web Audio, so there are no audio files; it starts after the
first tap or key press, as browsers require, and the speaker button mutes it.

## Size and loading

Release builds are the plaza's WASM: `opt-level = "z"`, LTO, one codegen unit and stripped
symbols, then `wasm-opt -Oz` (see `crates/plaza/index.html`), with only the Bevy features the plaza
uses and info/debug logging compiled out. Each renderer's build is about 19 MB, 5.8 MB gzipped.
`build.sh` remaps local paths out of the binary.

The page downloads the WASM itself to show real progress (the shell knows each build's size), then
bevy_asset_loader loads the models before the plaza is built, and Bevy tells the page when it has
drawn its first frames so the loading screen can go.

## Social preview

`static/og.jpg` is a 1200×630 shot of the plaza, used for `og:image` on every page. To redo it after
changing the plaza:

```bash
cargo run -p plaza -- --og-image /tmp/og.png
```

```bash
sips -s format jpeg -s formatOptions 82 /tmp/og.png --out static/og.jpg
```

## CV

`static/cv/kirill-lebedev-cv.pdf` and `-ru.pdf` are printed from `portfolio.ron`, so redo them after
changing the content. Each language's page links its own PDF.

```bash
cargo run -p classic -- --cv
```

Headless Chrome does the printing. Set `CHROME` to its binary if it isn't in the usual place. Run it
on macOS: the CV uses Avenir Next, which ships with macOS. The PDFs are committed, so CI doesn't need
Chrome. The command warns if a CV runs past 2 pages. The page is `crates/classic/templates/cv.html`
with `crates/classic/assets/cv.css`.

## Analytics

Cloudflare Web Analytics (cookie-free, no banner). The beacon token is `site.cloudflare_analytics`
in `portfolio.ron`; remove it to turn analytics off.

## Run locally

Needs Rust, the `wasm32-unknown-unknown` target and [trunk](https://trunkrs.dev).

```bash
./build.sh
python3 -m http.server 8080 --directory dist
```

Then open http://localhost:8080/. For quick plaza iteration, `trunk serve` in `crates/plaza`
serves the dev page on port 8081, and `cargo run -p plaza` opens a native window.

## Editing content

Text is either a plain string, shown as-is in every language, or `(en: "...", ru: "...")`.
Dates are `"YYYY-MM"`, or `"YYYY"` when the month isn't known. A job or project
without an `end` is ongoing; a project with a `start` and no `end` ran until its job ended.

## Credits

3D models: [Mini Skate](https://kenney.nl/assets/mini-skate) by Kenney, CC0.

## Deploy setup

1. In the repo settings, set Pages → Source to **GitHub Actions**.
2. Set Pages → Custom domain to `me.bibazavr.fyi` and enable HTTPS. Actions deployments
   ignore the `CNAME` file, so the setting is what counts.
3. DNS: `me` CNAME → `bibazavr.github.io`.
