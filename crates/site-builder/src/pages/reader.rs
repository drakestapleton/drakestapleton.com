use maud::{html, Markup, PreEscaped};
use pulldown_cmark::{html::push_html, Options, Parser};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WorkFrontmatter {
    pub title: String,
    pub slug: String,
    pub date: String,
    pub summary: String,
}

fn wrap_tables_for_scroll(html: &str) -> String {
    if !html.contains("<table>") {
        return html.to_string();
    }

    let mut out = String::with_capacity(html.len() + 64);
    let mut rest = html;
    let mut depth: usize = 0;

    while !rest.is_empty() {
        let next_open = rest.find("<table>");
        let next_close = rest.find("</table>");

        match (next_open, next_close) {
            (Some(open_idx), Some(close_idx)) if open_idx < close_idx => {
                out.push_str(&rest[..open_idx]);
                if depth == 0 {
                    out.push_str("<div class=\"table-scroll\"><table>");
                } else {
                    out.push_str("<table>");
                }
                depth += 1;
                rest = &rest[open_idx + "<table>".len()..];
            }
            (Some(open_idx), None) => {
                out.push_str(&rest[..open_idx]);
                if depth == 0 {
                    out.push_str("<div class=\"table-scroll\"><table>");
                } else {
                    out.push_str("<table>");
                }
                depth += 1;
                rest = &rest[open_idx + "<table>".len()..];
            }
            (_, Some(close_idx)) => {
                out.push_str(&rest[..close_idx]);
                if depth == 1 {
                    out.push_str("</table></div>");
                    depth = 0;
                } else if depth > 1 {
                    out.push_str("</table>");
                    depth -= 1;
                } else {
                    out.push_str("</table>");
                }
                rest = &rest[close_idx + "</table>".len()..];
            }
            (None, None) => {
                out.push_str(rest);
                break;
            }
        }
    }

    if depth > 0 {
        out.push_str("</div>");
    }

    out
}

fn render_markdown_to_html(markdown_content: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(markdown_content, options);
    let mut html_output = String::new();
    push_html(&mut html_output, parser);
    wrap_tables_for_scroll(&html_output)
}

pub fn parse_work_markdown(raw: &str) -> (Option<WorkFrontmatter>, String) {
    if raw.starts_with("---\n") || raw.starts_with("---\r\n") {
        let rest = &raw[4..];
        if let Some(end_idx) = rest.find("\n---") {
            let frontmatter_str = &rest[..end_idx];
            let markdown_content = rest[end_idx + 4..]
                .trim_start_matches('\n')
                .trim_start_matches('\r');

            let mut title = String::new();
            let mut slug = String::new();
            let mut date = String::new();
            let mut summary = String::new();

            for line in frontmatter_str.lines() {
                let trimmed = line.trim();
                if let Some((k, v)) = trimmed.split_once(':') {
                    let key = k.trim();
                    let val = v.trim().trim_matches('"').trim_matches('\'');
                    match key {
                        "title" => title = val.to_string(),
                        "slug" => slug = val.to_string(),
                        "date" => date = val.to_string(),
                        "summary" => summary = val.to_string(),
                        _ => {}
                    }
                }
            }

            let meta = WorkFrontmatter {
                title,
                slug,
                date,
                summary,
            };

            return (Some(meta), render_markdown_to_html(markdown_content));
        }
    }

    (None, render_markdown_to_html(raw))
}

pub fn render_reader_page(meta: &WorkFrontmatter, html_body: &str) -> Markup {
    html! {
        article class="reader" {
            header class="reader-header" {
                p class="reader-date" { (meta.date) }
                h1 { (meta.title) }
                p class="reader-summary" { (meta.summary) }
            }
            div class="reader-content" {
                (PreEscaped(html_body))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_markdown_tables_in_table_scroll() {
        let md = "---\ntitle: \"Table Test\"\nslug: \"table-test\"\ndate: \"2026\"\nsummary: \"Summary\"\n---\n\n| Col A | Col B |\n|---|---|\n| 1 | 2 |\n";
        let (meta, html) = parse_work_markdown(md);
        assert!(meta.is_some());
        assert!(html.contains("<div class=\"table-scroll\"><table>"));
        assert!(html.contains("</table></div>"));
    }

    #[test]
    fn wraps_tables_without_frontmatter() {
        let md = "| A | B |\n|---|---|\n| x | y |\n";
        let (meta, html) = parse_work_markdown(md);
        assert!(meta.is_none());
        assert!(html.contains("<div class=\"table-scroll\"><table>"));
        assert!(html.contains("</table></div>"));
    }
}
