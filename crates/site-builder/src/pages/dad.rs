use maud::{html, Markup};

struct TributeChapter {
    label: &'static str,
    title: &'static str,
    body: &'static [&'static str],
}

const CHAPTERS: &[TributeChapter] = &[
    TributeChapter {
        label: "The choice",
        title: "He chose us.",
        body: &[
            "He met my mom through work. He was twenty-eight, still young, with his whole life ahead of him. My brother and I were four and six. Most men his age would have walked away from that. He stepped forward instead.",
            "From the first day, I carried none of his blood. He loved me completely anyway. Loving us was his choice, and he made it with everything he had.",
            "He filled the space our biological father left. On December 3, 2007, the court made official what was already true: he adopted my brother and me, and we became Ballentines. We celebrate that date every year as Ballentine Day.",
        ],
    },
    TributeChapter {
        label: "The lessons",
        title: "He taught me how to work, survive, and love.",
        body: &[
            "He taught me how to work: show up, finish the job, and take pride in the doing. He taught me how to survive: stand back up, keep moving, and outlast the hard season.",
            "He taught me to give my life to something bigger than myself. He lived that lesson every day, driving nearly two hours each way to provide for us because he loved his craft and took pride in his trade.",
        ],
    },
    TributeChapter {
        label: "The man",
        title: "He showed me how to be a man.",
        body: &[
            "Face the hard day head-on. Keep going when quitting looks easy. Love yourself, and love your neighbor more than yourself. Always. Always.",
            "He was a gifted carpenter and a junior preacher who loved the Bible and Jesus. He taught me to love every single person I encounter, and that our highest duty on this earth is to give back to humanity.",
            "He taught me how to love people, kids most of all. He gave me a model of the steady life I could build, at a time when I doubted myself and blamed myself for how my biological father treated me. His steady love taught me otherwise.",
        ],
    },
    TributeChapter {
        label: "The rock",
        title: "Rocks hold steady.",
        body: &[
            "A rock holds steady through every storm. That was my dad. He has been gone since 2019, and I still feel him with me, steady as ever, through every new door.",
            "I carry his lessons into everything I build. I miss him, I am grateful for every lesson he put into me, and I still want to make him proud.",
            "Every time I love someone, my dad flows through me: what he taught me, what he instilled in me, what he showed me. In our family we say love you to the moon and back, and that promise still runs straight from Red Tuttle Rd to every room I walk into.",
        ],
    },
];

pub fn render_dad() -> Markup {
    html! {
        div class="wrap portrait-wrap dad-page" {
            header class="page-intro" {
                p class="kicker" { "IN LOVING MEMORY · RUSSELL BALLENTINE" }
                h1 { "My dad was my rock." }
                div class="portrait-deck" {
                    p { "Mom is my everything. My family is my everything. My dad was my rock. Love you to the moon and back, Dad." }
                }
            }

            figure class="memorial-photo" aria-label="Tribute to Russell Ballentine" {
                blockquote class="mom-quote" style="margin: 0;" {
                    "\"A father chooses his family, loves his neighbor without condition, and builds steady ground that outlasts him.\""
                }
                figcaption { "Russell Ballentine · Ballentine Day: December 3, 2007 · In memory since 2019" }
            }

            section class="dad-keepsake-section" aria-labelledby="dad-photos-heading" {
                p class="portrait-index" { "FAMILY KEEPSAKES · RUSSELL BALLENTINE" }
                h2 id="dad-photos-heading" { "Steady through every season." }
                div class="dad-keepsake-grid" {
                    figure class="dad-keepsake-card is-portrait" {
                        img
                            src="/images/ballentine-family-2007.jpg"
                            alt="Mom, Dad Russell Ballentine, young Michael Drake, and his brother by the Christmas tree in November 2007, days before Ballentine Day"
                            loading="eager";
                        figcaption {
                            "November 2007 by the Christmas tree, days before Ballentine Day (December 3, 2007) when Dad officially adopted my brother and me."
                        }
                    }
                    figure class="dad-keepsake-card" {
                        img
                            src="/images/dad-red-grad-cap-2012.jpg"
                            alt="Dad Russell Ballentine wearing Michael Drake's red 2012 high school graduation cap smiling proudly in the green yard"
                            decoding="async";
                        figcaption {
                            "May 2012: Dad wearing my red high school graduation cap in the yard along Red Tuttle Rd."
                        }
                    }
                    figure class="dad-keepsake-card" {
                        img
                            src="/images/dad-and-drake.jpg"
                            alt="Michael Drake in his WKU shirt laughing beside Dad Russell Ballentine wearing a Santa beard at Christmas 2012"
                            decoding="async";
                        figcaption {
                            "December 2012: laughing with Dad in a Santa beard at Christmas, steady and full of humor."
                        }
                    }
                    figure class="dad-keepsake-card" {
                        img
                            src="/images/dad-and-drake-grilling.jpg"
                            alt="Michael Drake and Dad Russell Ballentine grilling steaks together on the back porch overlooking the green hill"
                            decoding="async";
                        figcaption {
                            "Out on the back porch grilling together, overlooking the green hill and barn."
                        }
                    }
                    figure class="dad-keepsake-card is-portrait" {
                        img
                            src="/images/wku-grad-dad-honors-2016.jpg"
                            alt="Michael Drake holding his Western Kentucky University Honors College diploma beside Dad Russell Ballentine in May 2016"
                            decoding="async";
                        figcaption {
                            "May 2016 at Western Kentucky University: standing beside Dad with my Honors diploma carrying his Ballentine surname."
                        }
                    }
                    figure class="dad-keepsake-card" {
                        img
                            src="/images/dad-bike-hill-2008.jpg"
                            alt="Dad Russell Ballentine riding a mountain bike across the sunlit green Tennessee hill with young Michael Drake biking right behind him in May 2008"
                            decoding="async";
                        figcaption {
                            "May 2008: Dad mountain biking across the green hill on Red Tuttle Rd with me right behind him."
                        }
                    }
                    figure class="dad-keepsake-card is-portrait" {
                        img
                            src="/images/dad-drake-boat-2014.jpg"
                            alt="Dad Russell Ballentine smiling beside Michael Drake pulling a wide-eyed mischievous grin on a boat at sunset in August 2014"
                            decoding="async";
                        figcaption {
                            "August 2014 on the water at sunset: Dad steady as ever beside my classic mischievous grin."
                        }
                    }
                    figure class="dad-keepsake-card" {
                        img
                            src="/images/family-monopoly-christmas-2016.jpg"
                            alt="Christmas morning Monopoly around the table with brother, Summer laughing, Michael Drake in his WKU Big Red shirt, and Dad Russell Ballentine"
                            decoding="async";
                        figcaption {
                            "Christmas 2016: Monopoly around the table with Dad, my brother, and Summer beside the tree."
                        }
                    }
                }
            }

            section class="lesson-list" aria-label="Remembering Dad" {
                @for chapter in CHAPTERS {
                    article {
                        p class="lesson-label" { (chapter.label) }
                        div class="lesson-story" {
                            h2 { (chapter.title) }
                            @for paragraph in chapter.body {
                                p { (paragraph) }
                            }
                        }
                    }
                }
            }

            div class="portrait-actions" {
                a href="/" class="portrait-link" { "Return to Home" }
                a href="/path" class="portrait-link quiet" { "Read Career & Life Path" }
                a href="/atlas" class="portrait-link quiet" { "Explore Atlas" }
            }
        }
    }
}
