//! `cargo run -p classic -- --cv` prints the CV in every language to
//! `static/<site.cv>`, from the same content as the site. Headless Chrome does
//! the printing: set `CHROME` to its binary if it isn't in a usual place.
//!
//! The PDFs are committed, so the site build doesn't need Chrome. Print them
//! on macOS: the page uses Avenir Next, which ships with it.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use askama::Template;
use content::{Lang, Portfolio, Stats};

use crate::pages::CvPage;

pub fn print(
    root: &Path,
    portfolio: &Portfolio,
    stats: Option<&Stats>,
) -> Result<(), Box<dyn Error>> {
    let chrome =
        chrome().ok_or("can't find Chrome or Chromium; set CHROME to the path of its binary")?;
    let work = root.join("target/cv");
    fs::create_dir_all(&work)?;
    let base = file_url(&root.join("static"), true);

    for lang in Lang::ALL {
        let html = work.join(format!("cv-{}.html", lang.code()));
        fs::write(&html, CvPage::new(portfolio, lang, stats, &base).render()?)?;

        let pdf = root.join("static").join(portfolio.site.cv.get(lang));
        if let Some(dir) = pdf.parent() {
            fs::create_dir_all(dir)?;
        }
        let output = Command::new(&chrome)
            .arg("--headless")
            .arg("--disable-gpu")
            .arg("--no-first-run")
            .arg("--no-pdf-header-footer")
            .arg(format!("--user-data-dir={}", work.join("chrome").display()))
            .arg(format!("--print-to-pdf={}", pdf.display()))
            .arg(file_url(&html, false))
            .output()?;
        if !output.status.success() || !pdf.is_file() {
            return Err(format!(
                "Chrome couldn't print {}:\n{}",
                html.display(),
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        let pages = page_count(&fs::read(&pdf)?);
        println!("Printed {} ({pages} pages)", pdf.display());
        if pages > 2 {
            eprintln!("warning: the {} CV runs past 2 pages", lang.code());
        }
    }
    Ok(())
}

/// Chrome writes one `/Type /Page` dictionary per page.
fn page_count(pdf: &[u8]) -> usize {
    let needle = b"/Type /Page";
    pdf.windows(needle.len() + 1)
        .filter(|w| w.starts_with(needle) && !w[needle.len()].is_ascii_alphabetic())
        .count()
}

/// `CHROME`, then the usual install paths, then the usual names on `PATH`.
fn chrome() -> Option<PathBuf> {
    if let Some(path) = env::var_os("CHROME") {
        return Some(path.into());
    }
    let apps = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
    ];
    if let Some(app) = apps.iter().map(PathBuf::from).find(|p| p.is_file()) {
        return Some(app);
    }
    let names = [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
    ];
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .flat_map(|dir| names.map(|name| dir.join(name)))
        .find(|p| p.is_file())
}

/// A `file://` URL for an absolute path, with a trailing slash for a directory.
fn file_url(path: &Path, dir: bool) -> String {
    let mut url = String::from("file://");
    for byte in path.to_string_lossy().bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                url.push(char::from(byte))
            }
            _ => url.push_str(&format!("%{byte:02X}")),
        }
    }
    if dir {
        url.push('/');
    }
    url
}
