use maud::{html, Markup};
use crate::pages::data::WORK_ORDER;
use crate::pages::reader::WorkFrontmatter;

fn sort_works_canonically(works: &[WorkFrontmatter]) -> Vec<&WorkFrontmatter> {
    let mut ordered: Vec<&WorkFrontmatter> = works.iter().collect();
    ordered.sort_by_key(|work| {
        let rank = WORK_ORDER
            .iter()
            .position(|&slug| slug == work.slug)
            .unwrap_or(usize::MAX);
        (rank, work.slug.as_str())
    });
    ordered
}

pub fn render_works_index(works: &[WorkFrontmatter]) -> Markup {
    let ordered_works = sort_works_canonically(works);

    html! {
        div class="works-index-page container" style="max-width: var(--page); margin: 0 auto; padding: clamp(48px, 6vw, 96px) var(--gutter);" {
            header class="section-header" {
                p class="eyebrow" { "PUBLICATIONS & SYSTEM RECORDS" }
                h1 { "Works & Evidence Records" }
                p class="section-desc" {
                    "My architectural dossiers, verified engineering benchmarks, and documented production systems, ordered from early foundations to current work."
                }
            }

            div class="grid cards-grid" style="margin-top: 36px;" {
                @for work in &ordered_works {
                    @let canonical_href = format!("/works/{}/", work.slug);
                    article class="pillar-card" {
                        div class="pillar-marker" { (work.date) }
                        h2 style="font-family: var(--display); font-size: 1.5rem; margin: 0 0 12px;" {
                            a href=(canonical_href) { (work.title) }
                        }
                        p { (work.summary) }
                        a href=(canonical_href) class="card-link" { "Read Document →" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_work(slug: &str) -> WorkFrontmatter {
        WorkFrontmatter {
            title: format!("Title {slug}"),
            slug: slug.to_string(),
            date: "2026".to_string(),
            summary: format!("Summary for {slug}"),
        }
    }

    #[test]
    fn sorts_by_work_order_then_alphabetically() {
        let input = vec![
            make_work("zeta-extra"),
            make_work("research"),
            make_work("alpha-extra"),
            make_work("atlas-symphony"),
            make_work("aien"),
        ];
        let sorted = sort_works_canonically(&input);
        let slugs: Vec<&str> = sorted.iter().map(|w| w.slug.as_str()).collect();
        assert_eq!(
            slugs,
            vec!["atlas-symphony", "aien", "research", "alpha-extra", "zeta-extra"]
        );
    }

    #[test]
    fn renders_canonical_works_links() {
        let input = vec![make_work("research"), make_work("atlas-symphony")];
        let html = render_works_index(&input).into_string();
        assert!(html.contains("href=\"/works/atlas-symphony/\""));
        assert!(html.contains("href=\"/works/research/\""));
        let pos_symphony = html.find("/works/atlas-symphony/").unwrap();
        let pos_research = html.find("/works/research/").unwrap();
        assert!(pos_symphony < pos_research);
    }
}
