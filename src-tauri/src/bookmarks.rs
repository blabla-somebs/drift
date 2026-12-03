use scraper::{ElementRef, Html};
use serde::Serialize;
use std::{collections::HashSet, fs::File, io::Read, path::Path};
use tauri_plugin_dialog::DialogExt;
use url::Url;

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 20_000;
const MAX_DEPTH: usize = 64;
const MAX_NAME: usize = 512;
const MAX_URL_BYTES: usize = 16_384;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub folder: Vec<String>,
}

pub async fn import_bookmarks(app: tauri::AppHandle) -> Result<Vec<Bookmark>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Import bookmarks")
            .add_filter("HTML bookmarks", &["html", "htm"])
            .blocking_pick_file()
        else {
            return Ok(Vec::new());
        };
        let path = file.into_path().map_err(|_| "Select a local HTML file.".to_owned())?;
        read_bookmarks(&path)
    })
    .await
    .map_err(|_| "The bookmark import could not finish.".to_owned())?
}

fn read_bookmarks(path: &Path) -> Result<Vec<Bookmark>, String> {
    let file = File::open(path).map_err(|err| format!("Could not open bookmarks: {err}"))?;
    let metadata = file.metadata().map_err(|err| format!("Could not inspect bookmarks: {err}"))?;
    if !metadata.is_file() {
        return Err("Select a regular HTML file.".into());
    }
    if metadata.len() > MAX_BYTES as u64 {
        return Err("The bookmark file is larger than 8 MiB.".into());
    }
    let mut bytes = Vec::new();
    file.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes)
        .map_err(|err| format!("Could not read bookmarks: {err}"))?;
    if bytes.len() > MAX_BYTES {
        return Err("The bookmark file is larger than 8 MiB.".into());
    }
    let html = std::str::from_utf8(&bytes).map_err(|_| "Bookmarks must be in UTF-8 HTML format.")?;
    parse_bookmarks(html.strip_prefix('\u{feff}').unwrap_or(html))
}

fn label(element: ElementRef<'_>) -> String {
    element.text().flat_map(str::chars).take(MAX_NAME).collect::<String>().trim().to_owned()
}

fn parse_bookmarks(html: &str) -> Result<Vec<Bookmark>, String> {
    enum Visit<'a> {
        Enter(ElementRef<'a>),
        CloseList(bool),
    }

    let document = Html::parse_document(html);
    let mut todo = vec![Visit::Enter(document.root_element())];
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    let mut folder = Vec::new();
    let mut pending_folder = None;
    let mut list_depth = 0;

    while let Some(event) = todo.pop() {
        let element = match event {
            Visit::CloseList(pushed) => {
                pending_folder = None;
                list_depth -= 1;
                if pushed {
                    folder.pop();
                }
                continue;
            }
            Visit::Enter(element) => element,
        };
        match element.value().name() {
            "script" | "style" | "template" => continue,
            "dt" => pending_folder = None,
            "dl" => {
                list_depth += 1;
                if list_depth > MAX_DEPTH {
                    return Err("The bookmark file has too many nested folders.".into());
                }
                let pushed = if let Some(name) = pending_folder.take() {
                    folder.push(name);
                    true
                } else {
                    false
                };
                todo.push(Visit::CloseList(pushed));
            }
            "h3" if list_depth > 0 => {
                let name = label(element);
                pending_folder = Some(if name.is_empty() { "Untitled folder".into() } else { name });
                continue;
            }
            "a" if list_depth > 0 => {
                pending_folder = None;
                let Some(raw) = element.value().attr("href") else { continue; };
                let raw = raw.trim();
                if raw.len() > MAX_URL_BYTES {
                    continue;
                }
                let Ok(url) = Url::parse(raw) else { continue; };
                if !matches!(url.scheme(), "http" | "https")
                    || url.host_str().is_none()
                    || !url.username().is_empty()
                    || url.password().is_some()
                {
                    continue;
                }
                let url: String = url.into();
                if seen.insert(url.clone()) {
                    if result.len() == MAX_ENTRIES {
                        return Err("The bookmark file contains more than 20,000 unique links.".into());
                    }
                    let title = label(element);
                    result.push(Bookmark {
                        title: if title.is_empty() { url.clone() } else { title },
                        url,
                        folder: folder.clone(),
                    });
                }
                continue;
            }
            _ => {}
        }
        // Reverse the siblings for source-order DFS without unbounded call-stack recursion.
        let start = todo.len();
        todo.extend(element.children().filter_map(ElementRef::wrap).map(Visit::Enter));
        todo[start..].reverse();
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chromium_nesting_entities_and_dedup() {
        let input = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
        <TITLE>Bookmarks</TITLE><H1>Bookmarks</H1>
        <DL><p>
          <DT><H3 PERSONAL_TOOLBAR_FOLDER="true">Bookmarks bar</H3>
          <DL><p>
            <DT><H3>Dev &amp; Games</H3>
            <DL><p>
              <DT><A HREF="https://example.com/?a=1&amp;b=2">Rust &amp; games &#128640;</A>
              <DT><A HREF="https://EXAMPLE.com/?a=1&amp;b=2">duplicate</A>
            </DL><p>
            <DT><A HREF="http://example.org">Plain</A>
          </DL><p>
          <DT><A HREF="https://example.net">Root</A>
        </DL><p>"#;
        let items = parse_bookmarks(input).unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].folder, ["Bookmarks bar", "Dev & Games"]);
        assert_eq!(items[0].title, "Rust & games 🚀");
        assert_eq!(items[0].url, "https://example.com/?a=1&b=2");
        assert_eq!(items[1].folder, ["Bookmarks bar"]);
        assert!(items[2].folder.is_empty());
    }

    #[test]
    fn firefox_explicit_tags_and_rejected_schemes() {
        let input = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
        <meta http-equiv="Content-Type" content="text/html; charset=UTF-8">
        <DL><p>
          <DT><H3>Firefox</H3></DT>
          <DL><p>
            <DT><A HREF="javascript&#58;alert(1)">Bookmarklet</A></DT>
            <DT><A HREF="data:text/html,unsafe">Unsafe</A></DT>
            <DT><A HREF="file:///etc/passwd">File</A></DT>
            <DT><A HREF="https://user:pass@example.org/">Credentials</A></DT>
            <DT><A HREF="https://example.org/help">Help &#x26; tips</A></DT>
          </DL><p>
        </DL>"#;
        let items = parse_bookmarks(input).unwrap();
        assert_eq!(items, [Bookmark {
            title: "Help & tips".into(),
            url: "https://example.org/help".into(),
            folder: vec!["Firefox".into()],
        }]);
    }
}