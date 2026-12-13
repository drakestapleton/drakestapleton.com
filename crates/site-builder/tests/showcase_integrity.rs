use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDist {
    path: PathBuf,
}

impl TempDist {
    fn new(prefix: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("{prefix}_{pid}_{nanos}"));
        fs::create_dir_all(&path).expect("failed to create temporary dist dir");
        Self { path }
    }
}

impl Drop for TempDist {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

const WORK_ORDER: [&str; 10] = [
    "atlas-symphony",
    "atlas-harness",
    "mobdev-panel-arena",
    "defiantmob",
    "beltbrain",
    "dhg-hive",
    "foundations-2025",
    "aien",
    "aegis",
    "research",
];

const HTML_ROUTES_AND_FILES: [(&str, &str); 37] = [
    ("/", "index.html"),
    ("/404", "404.html"),
    ("/path", "path/index.html"),
    ("/what-i-learned", "what-i-learned/index.html"),
    ("/dad", "dad/index.html"),
    ("/wku", "wku/index.html"),
    ("/interest", "interest/index.html"),
    ("/software", "software/index.html"),
    ("/evidence", "evidence/index.html"),
    ("/atlas", "atlas/index.html"),
    ("/symphony", "symphony/index.html"),
    ("/symphony/first", "symphony/first/index.html"),
    ("/symphony/workflow", "symphony/workflow/index.html"),
    ("/symphony/map", "symphony/map/index.html"),
    ("/scholar", "scholar/index.html"),
    ("/scholar/omega", "scholar/omega/index.html"),
    ("/works", "works/index.html"),
    ("/works/atlas-symphony", "works/atlas-symphony/index.html"),
    ("/works/atlas-harness", "works/atlas-harness/index.html"),
    ("/works/mobdev-panel-arena", "works/mobdev-panel-arena/index.html"),
    ("/works/defiantmob", "works/defiantmob/index.html"),
    ("/works/beltbrain", "works/beltbrain/index.html"),
    ("/works/dhg-hive", "works/dhg-hive/index.html"),
    ("/works/foundations-2025", "works/foundations-2025/index.html"),
    ("/works/aien", "works/aien/index.html"),
    ("/works/aegis", "works/aegis/index.html"),
    ("/works/research", "works/research/index.html"),
    ("/atlas-symphony", "atlas-symphony/index.html"),
    ("/atlas-harness", "atlas-harness/index.html"),
    ("/mobdev-panel-arena", "mobdev-panel-arena/index.html"),
    ("/defiantmob", "defiantmob/index.html"),
    ("/beltbrain", "beltbrain/index.html"),
    ("/dhg-hive", "dhg-hive/index.html"),
    ("/foundations-2025", "foundations-2025/index.html"),
    ("/aien", "aien/index.html"),
    ("/aegis", "aegis/index.html"),
    ("/research", "research/index.html"),
];

const ROOT_STATIC_FILES: [&str; 8] = [
    "CNAME",
    ".nojekyll",
    "favicon.svg",
    "og.png",
    "og-card.svg",
    "llms.txt",
    "sitemap.xml",
    "robots.txt",
];

const SITEMAP_ROUTES: [&str; 29] = [
    "/",
    "/works/",
    "/scholar/",
    "/scholar/omega/",
    "/dad/",
    "/wku/",
    "/path/",
    "/what-i-learned/",
    "/software/",
    "/evidence/",
    "/atlas/",
    "/symphony/",
    "/symphony/first/",
    "/symphony/workflow/",
    "/symphony/map/",
    "/interest/",
    "/aien/",
    "/aegis/",
    "/research/",
    "/works/atlas-symphony/",
    "/works/atlas-harness/",
    "/works/mobdev-panel-arena/",
    "/works/defiantmob/",
    "/works/beltbrain/",
    "/works/dhg-hive/",
    "/works/foundations-2025/",
    "/works/aien/",
    "/works/aegis/",
    "/works/research/",
];

const REQUIRED_REFERENCED_ASSETS: [&str; 43] = [
    "/images/red-tuttle-rd.jpg",
    "/images/wku-hill-campus.jpg",
    "/images/industry-bench.jpg",
    "/images/basement-allen-imac.jpg",
    "/images/basement-dgx-spark.jpg",
    "/images/drake-and-mom-graduation.jpg",
    "/images/mom-graduation-ceremony.jpg",
    "/images/granny-and-papa.jpg",
    "/images/granny-and-boys-easter.jpg",
    "/images/red-tuttle-thanksgiving.jpg",
    "/images/dad-and-drake.jpg",
    "/images/hs-red-robe-portrait-2012.jpg",
    "/images/hs-red-robe-family-2012.jpg",
    "/images/hs-red-robe-papa-granny-2012.jpg",
    "/images/papa-red-grad-cap-2012.jpg",
    "/images/dad-red-grad-cap-2012.jpg",
    "/images/ballentine-family-2007.jpg",
    "/images/family-monopoly-christmas-2016.jpg",
    "/images/dad-and-drake-grilling.jpg",
    "/images/wku-grad-dad-mom-2016.jpg",
    "/images/wku-grad-granny-brother-2016.jpg",
    "/images/wku-grad-dad-honors-2016.jpg",
    "/images/wku-diddle-arena-2016.jpg",
    "/images/little-league-baseball.jpg",
    "/images/dad-bike-hill-2008.jpg",
    "/images/dog-red-grad-cap-papa-2012.jpg",
    "/images/papa-porch-bunny-ears.jpg",
    "/images/dad-drake-boat-2014.jpg",
    "/images/mom-ged-drake-cap-2016.jpg",
    "/images/wku-hoodie-lost-river-cave-2016.jpg",
    "/images/wku-tem-nanorods-2018.jpg",
    "/images/wku-qd-amber-glow-2018.jpg",
    "/images/wku-qd-red-uv-2018.jpg",
    "/images/wku-schlenk-hood-2018.jpg",
    "/images/wku-blue-uv-cuvette-2018.jpg",
    "/images/aien-avatar.mp4",
    "/images/aien-avatar-poster.webp",
    "/js/showcase.js",
    "/js/flywheel-zoom.js",
    "/assets/style.css",
    "/assets/reader.css",
    "/assets/engine.css",
    "/assets/interest.css",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("site-builder manifest must be under <repo>/crates/site-builder")
        .to_path_buf()
}

fn run_builder(repo: &Path, args: &[&str]) {
    let bin = env!("CARGO_BIN_EXE_site-builder");
    let output = Command::new(bin)
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap_or_else(|e| panic!("failed to execute {bin} {args:?}: {e}"));

    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!(
            "site-builder {args:?} failed with status {}\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}",
            output.status
        );
    }
}

fn assert_non_empty_file(path: &Path, label: &str) {
    assert!(path.is_file(), "missing {label}: {}", path.display());
    let meta = fs::metadata(path).unwrap_or_else(|e| panic!("metadata failed for {}: {e}", path.display()));
    assert!(meta.len() > 0, "empty {label}: {}", path.display());
}

#[derive(Debug)]
struct TagRef {
    tag: String,
    attr: String,
    value: String,
}

fn extract_tag_attr(tag_src: &str, attr_name: &str) -> Option<String> {
    let lower = tag_src.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let orig_bytes = tag_src.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // Skip quoted attribute values when scanning for attribute names.
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            i += 1;
            continue;
        }

        if bytes[i..].starts_with(attr_name.as_bytes()) {
            let prev_ok = i == 0 || bytes[i - 1].is_ascii_whitespace();
            let after_name = i + attr_name.len();
            if prev_ok && after_name < bytes.len() {
                let mut j = after_name;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'=' {
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                        let quote = bytes[j];
                        j += 1;
                        let start = j;
                        while j < bytes.len() && bytes[j] != quote {
                            j += 1;
                        }
                        if j <= orig_bytes.len() {
                            return Some(
                                String::from_utf8_lossy(&orig_bytes[start..j]).into_owned(),
                            );
                        }
                    } else {
                        let start = j;
                        while j < bytes.len() && !bytes[j].is_ascii_whitespace() && bytes[j] != b'>' {
                            j += 1;
                        }
                        return Some(
                            String::from_utf8_lossy(&orig_bytes[start..j]).into_owned(),
                        );
                    }
                }
            }
        }
        i += 1;
    }

    None
}

fn find_tag_end(html: &str, start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'>' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn collect_html_refs(html: &str) -> Vec<TagRef> {
    let mut refs = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip comments
            if bytes[i..].starts_with(b"<!--") {
                if let Some(rel_end) = html[i + 4..].find("-->") {
                    i = i + 4 + rel_end + 3;
                    continue;
                } else {
                    break;
                }
            }

            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-') {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && (bytes[j].is_ascii_whitespace() || bytes[j] == b'>' || bytes[j] == b'/') {
                let tag_name = html[i + 1..j].to_ascii_lowercase();
                if let Some(end) = find_tag_end(html, j) {
                    let tag_body = &html[j..end];
                    let attrs: &[&str] = match tag_name.as_str() {
                        "a" | "link" => &["href"],
                        "img" | "script" => &["src"],
                        "video" => &["src", "poster"],
                        _ => &[],
                    };
                    for attr in attrs {
                        if let Some(val) = extract_tag_attr(tag_body, attr) {
                            refs.push(TagRef {
                                tag: tag_name.clone(),
                                attr: (*attr).to_string(),
                                value: val,
                            });
                        }
                    }
                    i = end + 1;
                    continue;
                }
            }
        }
        i += 1;
    }

    refs
}

fn strip_query_and_fragment(url: &str) -> &str {
    let no_frag = url.split('#').next().unwrap_or(url);
    no_frag.split('?').next().unwrap_or(no_frag)
}

fn resolve_internal_target(dist: &Path, raw_url: &str, must_be_asset: bool) -> Option<PathBuf> {
    let clean = strip_query_and_fragment(raw_url.trim());
    if !clean.starts_with('/') || clean.starts_with("//") {
        return None;
    }
    let rel = clean.trim_start_matches('/');
    if rel.is_empty() {
        if must_be_asset {
            return None;
        }
        let idx = dist.join("index.html");
        return idx.is_file().then_some(idx);
    }

    let direct = dist.join(rel);
    if direct.is_file() {
        return Some(direct);
    }

    if must_be_asset {
        return None;
    }

    let index_candidate = dist.join(rel.trim_end_matches('/')).join("index.html");
    if index_candidate.is_file() {
        return Some(index_candidate);
    }

    let html_candidate = dist.join(format!("{}.html", rel.trim_end_matches('/')));
    if html_candidate.is_file() {
        return Some(html_candidate);
    }

    None
}

fn collect_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    if !dir.exists() {
        return;
    }
    for entry in fs::read_dir(dir).expect("failed to read directory") {
        let entry = entry.expect("valid dir entry");
        let p = entry.path();
        if p.is_dir() {
            collect_files_recursive(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn extract_inline_scripts(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut scripts = Vec::new();
    let mut pos = 0;

    while let Some(rel_start) = lower[pos..].find("<script") {
        let start = pos + rel_start;
        let Some(tag_end) = find_tag_end(html, start + 7) else {
            break;
        };
        let attrs = &html[start + 7..tag_end];
        let body_start = tag_end + 1;
        if let Some(rel_close) = lower[body_start..].find("</script>") {
            let body_end = body_start + rel_close;
            if extract_tag_attr(attrs, "src").is_none() {
                scripts.push(html[body_start..body_end].to_string());
            }
            pos = body_end + "</script>".len();
        } else {
            break;
        }
    }

    scripts
}

fn contains_standalone_marker(haystack: &str, marker: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mbytes = marker.as_bytes();
    let mut start = 0;
    while let Some(idx) = haystack[start..].find(marker) {
        let abs = start + idx;
        let before_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let after = abs + mbytes.len();
        let after_ok = after >= bytes.len() || !bytes[after].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        start = abs + mbytes.len();
    }
    false
}

fn extract_main_body_without_header(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let main_slice = if let Some(m_start) = lower.find("<main") {
        if let Some(gt) = find_tag_end(html, m_start) {
            if let Some(m_end) = lower[gt + 1..].find("</main>") {
                &html[gt + 1..gt + 1 + m_end]
            } else {
                &html[gt + 1..]
            }
        } else {
            html
        }
    } else {
        html
    };

    let main_lower = main_slice.to_ascii_lowercase();
    if let Some(h_start) = main_lower.find("<header") {
        if let Some(h_end_rel) = main_lower[h_start..].find("</header>") {
            let after_header = h_start + h_end_rel + "</header>".len();
            return format!("{}{}", &main_slice[..h_start], &main_slice[after_header..]);
        }
    }
    main_slice.to_string()
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    haystack.match_indices(needle).count()
}

#[test]
fn showcase_build_verify_links_assets_and_contracts() {
    let repo = repo_root();
    let temp = TempDist::new("site_builder_showcase_integrity");
    let dist_arg = temp.path.to_str().expect("temp path must be valid UTF-8");

    // 1. Build into isolated temp dir and run built-in verify mode.
    run_builder(&repo, &["build", dist_arg]);
    run_builder(&repo, &["verify", dist_arg]);

    // 2. Assert all 36 HTML files and all 8 root static files exist and are non-empty.
    for (route, rel_path) in HTML_ROUTES_AND_FILES {
        let p = temp.path.join(rel_path);
        assert_non_empty_file(&p, &format!("HTML route {route}"));
    }
    for root_file in ROOT_STATIC_FILES {
        let p = temp.path.join(root_file);
        assert_non_empty_file(&p, &format!("root static file {root_file}"));
    }

    // 3. Assert sitemap.xml includes all canonical routes with exact trailing slashes.
    let sitemap = fs::read_to_string(temp.path.join("sitemap.xml"))
        .expect("failed to read generated sitemap.xml");
    for route in SITEMAP_ROUTES {
        let expected_loc = format!("<loc>https://www.drakestapleton.com{route}</loc>");
        assert!(
            sitemap.contains(&expected_loc),
            "sitemap.xml missing canonical route {route} ({expected_loc})"
        );
    }
    let sitemap_loc_count = count_occurrences(&sitemap, "<loc>");
    assert_eq!(
        sitemap_loc_count,
        SITEMAP_ROUTES.len(),
        "sitemap.xml URL count mismatch"
    );

    // 4. Parse every internal link/media/style/script reference across all 36 HTML files,
    //    check privacy/unslop/no-library invariants, and collect referenced assets.
    let mut referenced_assets: BTreeSet<String> = BTreeSet::new();

    for (route, rel_path) in HTML_ROUTES_AND_FILES {
        let html_path = temp.path.join(rel_path);
        let html = fs::read_to_string(&html_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", html_path.display()));
        let html_lower = html.to_ascii_lowercase();

        // Zero nested <main> landmarks (count <main occurrences per file <= 1).
        let main_count = count_occurrences(&html_lower, "<main");
        assert!(
            main_count <= 1,
            "nested <main> landmark detected in {route} ({rel_path}): found {main_count}"
        );

        // Zero inline background: var(--white) (dark-mode contrast regression guard).
        assert!(
            !html_lower.contains("background: var(--white)")
                && !html_lower.contains("background:var(--white)"),
            "forbidden inline 'background: var(--white)' detected in {route} ({rel_path})"
        );

        // Verify canonical, og:url, and valid JSON-LD on every HTML route.
        let expected_canonical = if route == "/" {
            "https://www.drakestapleton.com/".to_string()
        } else if route == "/404" {
            "https://www.drakestapleton.com/404.html".to_string()
        } else {
            format!("https://www.drakestapleton.com{route}/")
        };
        assert!(
            html.contains(&format!("<link rel=\"canonical\" href=\"{expected_canonical}\">")),
            "route {route} missing canonical {expected_canonical}"
        );
        assert!(
            html.contains(&format!("<meta property=\"og:url\" content=\"{expected_canonical}\">")),
            "route {route} missing og:url {expected_canonical}"
        );
        let ld_open = "<script type=\"application/ld+json\">";
        let ld_start = html
            .find(ld_open)
            .unwrap_or_else(|| panic!("route {route} missing JSON-LD script"));
        let ld_rest = &html[ld_start + ld_open.len()..];
        let ld_end = ld_rest
            .find("</script>")
            .unwrap_or_else(|| panic!("route {route} unterminated JSON-LD script"));
        let ld_val: serde_json::Value = serde_json::from_str(&ld_rest[..ld_end])
            .unwrap_or_else(|e| panic!("route {route} invalid JSON-LD: {e}"));
        if route == "/" {
            let graph = ld_val["@graph"].as_array().expect("home JSON-LD missing @graph");
            let person = graph
                .iter()
                .find(|n| n["@type"] == "Person")
                .expect("home JSON-LD missing Person");
            assert_eq!(person["name"], "Michael Drake Ballentine (Stapleton)");
            assert!(
                graph.iter().any(|n| n["@type"] == "WebSite"),
                "home JSON-LD missing WebSite"
            );
        } else {
            assert_eq!(
                ld_val["url"].as_str(),
                Some(expected_canonical.as_str()),
                "subpage {route} JSON-LD url mismatch"
            );
            assert_eq!(
                ld_val["author"]["@id"].as_str(),
                Some("https://www.drakestapleton.com/#person"),
                "subpage {route} JSON-LD missing Person author reference"
            );
        }

        // Zero em/en dashes.
        assert!(
            !html.contains('\u{2014}'),
            "forbidden em dash in {route} ({rel_path})"
        );
        assert!(
            !html.contains('\u{2013}'),
            "forbidden en dash in {route} ({rel_path})"
        );

        // Zero third-party passive loads.
        for forbidden in [
            "fonts.googleapis.com",
            "fonts.gstatic.com",
            "googletagmanager",
            "google-analytics",
            "<iframe",
        ] {
            assert!(
                !html_lower.contains(forbidden),
                "forbidden third-party passive load '{forbidden}' in {route} ({rel_path})"
            );
        }

        // Zero stub/placeholder markers.
        assert!(
            !contains_standalone_marker(&html, "TODO"),
            "forbidden TODO marker in {route} ({rel_path})"
        );
        assert!(
            !contains_standalone_marker(&html, "FIXME"),
            "forbidden FIXME marker in {route} ({rel_path})"
        );
        assert!(
            !html_lower.contains("lorem ipsum"),
            "forbidden 'lorem ipsum' marker in {route} ({rel_path})"
        );
        assert!(
            !html_lower.contains("will live here"),
            "forbidden 'will live here' marker in {route} ({rel_path})"
        );
        for forbidden_title in ["lawmaker"] {
            assert!(
                !html_lower.contains(forbidden_title),
                "forbidden stale title/role '{forbidden_title}' in {route} ({rel_path})"
            );
        }

        // Zero pre-built JS framework/library hooks or inline scripts.
        for forbidden_attr in [
            "hx-ext",
            "hx-get",
            "hx-post",
            "hx-swap",
            "hx-target",
            "data-reactroot",
            "x-data=",
            "x-show=",
            "x-bind:",
        ] {
            assert!(
                !html_lower.contains(forbidden_attr),
                "forbidden library attribute '{forbidden_attr}' in {route} ({rel_path})"
            );
        }
        for inline in extract_inline_scripts(&html) {
            let inline_lower = inline.to_ascii_lowercase();
            for lib in ["htmx", "react", "chart.js", "d3", "alpine"] {
                assert!(
                    !inline_lower.contains(lib),
                    "forbidden pre-built JS library '{lib}' in inline script on {route}"
                );
            }
        }

        // Resolve all internal <a href>, <img src>, <video src/poster>, <link href>, <script src>.
        for tag_ref in collect_html_refs(&html) {
            let val_trimmed = tag_ref.value.trim();
            if val_trimmed.starts_with('/') && !val_trimmed.starts_with("//") {
                let must_be_asset = matches!(
                    (tag_ref.tag.as_str(), tag_ref.attr.as_str()),
                    ("img", "src")
                        | ("video", "src")
                        | ("video", "poster")
                        | ("link", "href")
                        | ("script", "src")
                );
                let resolved = resolve_internal_target(&temp.path, val_trimmed, must_be_asset)
                    .unwrap_or_else(|| {
                        panic!(
                            "broken internal target on {route}: <{} {}=\"{}\"> did not resolve to a non-empty file in dist/",
                            tag_ref.tag, tag_ref.attr, val_trimmed
                        )
                    });
                assert_non_empty_file(
                    &resolved,
                    &format!("target of <{} {}=\"{}\"> on {route}", tag_ref.tag, tag_ref.attr, val_trimmed),
                );
                if tag_ref.tag == "script" {
                    let src_lower = val_trimmed.to_ascii_lowercase();
                    for lib in ["htmx", "react", "chart.js", "d3", "alpine", "sse.js"] {
                        assert!(
                            !src_lower.contains(lib),
                            "forbidden script reference '{val_trimmed}' on {route}"
                        );
                    }
                }
                let clean = strip_query_and_fragment(val_trimmed).to_string();
                referenced_assets.insert(clean);
            }
        }
    }

    // 5. Verify dist/js/ contains zero pre-built JS libraries.
    let mut js_files = Vec::new();
    collect_files_recursive(&temp.path.join("js"), &mut js_files);
    assert!(!js_files.is_empty(), "dist/js/ must not be empty");
    for js_file in js_files {
        let name_lower = js_file
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        for forbidden_name in ["htmx", "react", "chart.js", "d3", "alpine", "sse.js"] {
            assert!(
                !name_lower.contains(forbidden_name),
                "forbidden pre-built JS file in dist/js/: {}",
                js_file.display()
            );
        }
        let body = fs::read_to_string(&js_file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", js_file.display()));
        let body_lower = body.to_ascii_lowercase();
        for lib in ["htmx", "react", "chart.js", "d3", "alpine"] {
            assert!(
                !contains_standalone_marker(&body_lower, lib),
                "forbidden pre-built JS library '{lib}' found inside {}",
                js_file.display()
            );
        }
    }

    // 6. Verify all required media, CSS, and JS assets are BOTH present and referenced.
    for asset in REQUIRED_REFERENCED_ASSETS {
        let disk_path = temp.path.join(asset.trim_start_matches('/'));
        assert_non_empty_file(&disk_path, &format!("required asset {asset}"));
        assert!(
            referenced_assets.contains(asset),
            "required asset {asset} exists in dist/ but was never referenced in any HTML file"
        );
    }

    // 7. Assert Section 3.3 exact interactive DOM contracts and home content invariants.
    let home_html = fs::read_to_string(temp.path.join("index.html")).unwrap();
    assert!(
        !home_html.contains("(3.92 GPA)"),
        "/ (index.html) must not contain inconsistent '(3.92 GPA)' undergrad string"
    );

    let software_html = fs::read_to_string(temp.path.join("software/index.html")).unwrap();
    for metric in ["lines", "commits", "tokens"] {
        assert!(
            software_html.contains(&format!("data-timeline-metric=\"{metric}\"")),
            "/software missing data-timeline-metric=\"{metric}\""
        );
        assert!(
            software_html.contains(&format!("data-timeline-panel=\"{metric}\"")),
            "/software missing data-timeline-panel=\"{metric}\""
        );
    }

    let evidence_html = fs::read_to_string(temp.path.join("evidence/index.html")).unwrap();
    for needle in [
        "data-claim-filter",
        "data-claim-filter=\"ALL\"",
        "data-claim-search",
        "data-claim-reset",
        "claim-card",
        "data-category",
        "data-claim-count",
        "data-claim-empty",
    ] {
        assert!(
            evidence_html.contains(needle),
            "/evidence missing required DOM contract '{needle}'"
        );
    }

    let omega_html = fs::read_to_string(temp.path.join("scholar/omega/index.html")).unwrap();
    for needle in [
        "data-omega-part=\"ALL\"",
        "data-omega-part=\"Part I\"",
        "data-omega-part=\"Part II\"",
        "data-omega-search",
        "data-omega-reset",
        "data-omega-count",
        "data-omega-empty",
        "data-part=\"Part I\"",
        "data-part=\"Part II\"",
    ] {
        assert!(
            omega_html.contains(needle),
            "/scholar/omega missing required DOM contract '{needle}'"
        );
    }
    let omega_card_count = count_occurrences(&omega_html, "data-omega-card");
    assert_eq!(
        omega_card_count, 12,
        "/scholar/omega must render 12 data-omega-card chapter items, found {omega_card_count}"
    );

    let symphony_workflow_html =
        fs::read_to_string(temp.path.join("symphony/workflow/index.html")).unwrap();
    assert!(
        symphony_workflow_html.contains("data-phase-select")
            && symphony_workflow_html.contains("data-phase-panel"),
        "/symphony/workflow missing data-phase-select or data-phase-panel"
    );

    let symphony_map_html = fs::read_to_string(temp.path.join("symphony/map/index.html")).unwrap();
    assert!(
        symphony_map_html.contains("data-track-select")
            && symphony_map_html.contains("data-track-panel"),
        "/symphony/map missing data-track-select or data-track-panel"
    );

    let atlas_html = fs::read_to_string(temp.path.join("atlas/index.html")).unwrap();
    for step in 1..=6 {
        assert!(
            atlas_html.contains(&format!("data-turn-step=\"{step}\"")),
            "/atlas missing data-turn-step=\"{step}\""
        );
        assert!(
            atlas_html.contains(&format!("data-turn-panel=\"{step}\"")),
            "/atlas missing data-turn-panel=\"{step}\""
        );
    }

    let home_html = fs::read_to_string(temp.path.join("index.html")).unwrap();
    assert!(
        home_html.contains("/js/flywheel-zoom.js")
            && home_html.contains("id=\"flywheel-stage\"")
            && home_html.contains("id=\"fwz-canvas\""),
        "/ missing interactive flywheel architecture map stage or flywheel-zoom.js"
    );

    let interest_html = fs::read_to_string(temp.path.join("interest/index.html")).unwrap();
    assert!(
        interest_html.contains("https://x.com/drakestapleton"),
        "/interest missing direct Twitter link https://x.com/drakestapleton"
    );

    // 8. Assert /symphony, /symphony/first, /symphony/workflow, /symphony/map do not clone body copy.
    let symphony_routes = [
        ("symphony", "symphony/index.html"),
        ("symphony/first", "symphony/first/index.html"),
        ("symphony/workflow", "symphony/workflow/index.html"),
        ("symphony/map", "symphony/map/index.html"),
    ];
    let mut symphony_bodies = Vec::new();
    for (name, rel) in symphony_routes {
        let html = fs::read_to_string(temp.path.join(rel)).unwrap();
        let body = extract_main_body_without_header(&html);
        assert!(
            !body.trim().is_empty(),
            "/{name} must have non-empty main body content"
        );
        symphony_bodies.push((name, body));
    }
    for i in 0..symphony_bodies.len() {
        for j in (i + 1)..symphony_bodies.len() {
            assert_ne!(
                symphony_bodies[i].1, symphony_bodies[j].1,
                "/{} and /{} rendered identical cloned body copy",
                symphony_bodies[i].0, symphony_bodies[j].0
            );
        }
    }

    // 9. Assert /works orders slugs deterministically per WORK_ORDER.
    let works_html = fs::read_to_string(temp.path.join("works/index.html")).unwrap();
    let works_main = extract_main_body_without_header(&works_html);
    let mut last_pos = None;
    for slug in WORK_ORDER {
        let target = format!("/works/{slug}");
        let pos = works_main.find(&target).unwrap_or_else(|| {
            panic!("/works index missing canonical link '{target}'")
        });
        if let Some(prev) = last_pos {
            assert!(
                pos > prev,
                "/works did not order '{slug}' ({pos}) after previous work ({prev}) per WORK_ORDER"
            );
        }
        last_pos = Some(pos);
    }
}
