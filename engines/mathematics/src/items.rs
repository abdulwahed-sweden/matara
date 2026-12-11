//! Assessment and practice items: representation, answer evaluation, the
//! fixed initial and final assessments, and generated practice.

use std::collections::BTreeSet;

use matara_core::value::Value;

use crate::fraction::{Check, Frac, FractionRule, check_fraction, gcd, parse_term};
use crate::text::{Text, same, t};
use crate::topic::{Misconception, Objective, bar};

/// Small deterministic pseudo-random generator (xorshift64*), seeded per
/// session so practice varies between students but is reproducible.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn seeded(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// Returns a value in `lo..=hi`.
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let span = u64::try_from(hi - lo + 1).unwrap_or(1).max(1);
        lo + i64::try_from(self.next() % span).unwrap_or(0)
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        let index = usize::try_from(self.range(0, items.len() as i64 - 1)).unwrap_or(0);
        items[index]
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = usize::try_from(self.range(0, i as i64)).unwrap_or(0);
            items.swap(i, j);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bar {
    pub parts: i64,
    pub shaded: i64,
}

/// An answer option of a choice item.
#[derive(Debug, Clone)]
pub struct Opt {
    pub label: Text,
    pub bar: Option<Bar>,
    pub correct: bool,
    /// The misconception that choosing this (wrong) option indicates.
    pub tag: Option<Misconception>,
}

fn opt(label: Text) -> Opt {
    Opt {
        label,
        bar: None,
        correct: false,
        tag: None,
    }
}

fn frac_opt(f: Frac) -> Opt {
    opt(same(f.to_string()))
}

impl Opt {
    fn right(mut self) -> Self {
        self.correct = true;
        self
    }

    fn tag(mut self, misconception: Misconception) -> Self {
        self.tag = Some(misconception);
        self
    }

    fn with_bar(mut self, parts: i64, shaded: i64) -> Self {
        self.bar = Some(Bar { parts, shaded });
        self
    }
}

/// Which term of the right-hand fraction is given in a missing-number item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    Numerator(i64),
    Denominator(i64),
}

#[derive(Debug, Clone)]
pub enum Format {
    /// Exactly one option is correct.
    Choice(Vec<Opt>),
    /// Select every correct option.
    Multi(Vec<Opt>),
    /// Enter a fraction.
    Fraction(FractionRule),
    /// Enter the missing term of `base = x/known` or `base = known/x`.
    /// In visual items, unchanged counts indicate counting parts.
    Number {
        base: Frac,
        known: Known,
        visual: bool,
    },
}

#[derive(Debug, Clone)]
pub struct Item {
    pub id: String,
    pub objective: Objective,
    pub level: u8,
    pub prompt: Text,
    /// Expression shown with the prompt, such as `2/3 = ?/12`.
    pub math: Option<String>,
    pub bars: Vec<Bar>,
    pub format: Format,
    /// Progressive hints for practice; unused in assessments.
    pub hints: Vec<Text>,
    pub solution: Text,
    pub answer: Text,
}

fn option_id(index: usize) -> String {
    char::from(b'a' + u8::try_from(index).unwrap_or(0)).to_string()
}

impl Item {
    /// Misconceptions an answer to this item can reveal.
    pub fn exposes(&self) -> BTreeSet<Misconception> {
        use Misconception::*;
        match &self.format {
            Format::Choice(options) | Format::Multi(options) => {
                options.iter().filter_map(|o| o.tag).collect()
            }
            Format::Fraction(rule) => {
                let mut set = BTreeSet::from([Additive, OnePartOnly, DifferentFactors, Inverted]);
                if rule.simplest {
                    set.insert(IncompleteSimplification);
                }
                set
            }
            Format::Number { visual, .. } => {
                let one_part = if *visual { PartsNotWhole } else { OnePartOnly };
                BTreeSet::from([Additive, DifferentFactors, Inverted, one_part])
            }
        }
    }

    /// Evaluates an answer. `Err` means the answer could not be read (for
    /// example a fraction typed as text) and should not count as an attempt.
    pub fn evaluate(&self, answer: &str) -> Result<(Check, Text), Text> {
        match &self.format {
            Format::Choice(options) => {
                let index = option_index(options, answer.trim()).ok_or_else(choose_option)?;
                let chosen = &options[index];
                let check = if chosen.correct {
                    Check::correct()
                } else {
                    Check::wrong(chosen.tag, None)
                };
                Ok((check, option_label(chosen)))
            }
            Format::Multi(options) => {
                let mut selected = BTreeSet::new();
                for id in answer.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    selected.insert(option_index(options, id).ok_or_else(choose_option)?);
                }
                if selected.is_empty() {
                    return Err(t(
                        "Markera minst ett alternativ.",
                        "اختر خيارًا واحدًا على الأقل.",
                    ));
                }
                let display = selected
                    .iter()
                    .map(|i| options[*i].label.sv.clone())
                    .collect::<Vec<_>>()
                    .join(", ");
                let wrong = selected.iter().find(|i| !options[**i].correct);
                let missed = options
                    .iter()
                    .enumerate()
                    .any(|(i, o)| o.correct && !selected.contains(&i));
                let check = match wrong {
                    Some(i) => Check::wrong(
                        options[*i].tag,
                        Some(t(
                            format!("{} är inte lika stort som de andra.", options[*i].label.sv),
                            format!("{} لا يساوي الكسور الأخرى.", options[*i].label.ar),
                        )),
                    ),
                    None if missed => Check::wrong(
                        None,
                        Some(t(
                            "Det du markerat stämmer, men det finns fler likvärdiga bråk.",
                            "ما اخترته صحيح، لكن توجد كسور متكافئة أخرى.",
                        )),
                    ),
                    None => Check::correct(),
                };
                Ok((check, same(display)))
            }
            Format::Fraction(rule) => {
                let given = Frac::parse(answer).ok_or_else(|| {
                    t(
                        "Skriv svaret som ett bråk med täljare och nämnare, till exempel 3/4.",
                        "اكتب الإجابة ككسر له بسط ومقام، مثل 3/4.",
                    )
                })?;
                Ok((check_fraction(rule, given), same(given.to_string())))
            }
            Format::Number {
                base,
                known,
                visual,
            } => {
                let x = parse_term(answer).ok_or_else(|| {
                    t(
                        "Skriv ett heltal, till exempel 8.",
                        "اكتب عددًا صحيحًا، مثل 8.",
                    )
                })?;
                let given = match known {
                    Known::Denominator(d) => Frac::new(x, *d),
                    Known::Numerator(_) if x == 0 => {
                        return Err(t("Nämnaren kan inte vara 0.", "لا يمكن أن يكون المقام 0."));
                    }
                    Known::Numerator(n) => Frac::new(*n, x),
                };
                let mut check = check_fraction(&FractionRule::equivalent_to(*base), given);
                if *visual && check.misconception == Some(Misconception::OnePartOnly) {
                    check.misconception = Some(Misconception::PartsNotWhole);
                }
                Ok((check, same(x.to_string())))
            }
        }
    }

    /// Student-facing representation. Never includes the correct answer.
    pub fn value(&self, attempt: u8, max_attempts: u8) -> Value {
        let format = match &self.format {
            Format::Choice(_) => "choice",
            Format::Multi(_) => "multi",
            Format::Fraction(_) => "fraction",
            Format::Number { .. } => "number",
        };
        let options = match &self.format {
            Format::Choice(options) | Format::Multi(options) => options
                .iter()
                .enumerate()
                .map(|(i, o)| {
                    Value::object([
                        ("id", Value::from(option_id(i))),
                        ("label", o.label.value()),
                        ("bar", o.bar.map(|b| bar(b.parts, b.shaded)).into()),
                    ])
                })
                .collect(),
            _ => Vec::new(),
        };
        let response = match &self.format {
            Format::Choice(_) => Value::object([("control", "single".into())]),
            Format::Multi(_) => {
                Value::object([("control", "multiple".into()), ("separator", ",".into())])
            }
            Format::Fraction(_) => Value::object([
                ("control", "fields".into()),
                ("layout", "fraction".into()),
                ("separator", "/".into()),
                (
                    "fields",
                    Value::List(vec![
                        numeric_field(t("Täljare", "البسط")),
                        numeric_field(t("Nämnare", "المقام")),
                    ]),
                ),
            ]),
            Format::Number { .. } => Value::object([
                ("control", "fields".into()),
                (
                    "fields",
                    Value::List(vec![numeric_field(t("Ditt svar", "إجابتك"))]),
                ),
            ]),
        };
        Value::object([
            ("id", Value::from(self.id.as_str())),
            ("objective", self.objective.value()),
            ("level", Value::from(self.level)),
            ("format", Value::from(format)),
            ("response", response),
            ("prompt", self.prompt.value()),
            ("math", self.math.clone().into()),
            (
                "bars",
                Value::List(self.bars.iter().map(|b| bar(b.parts, b.shaded)).collect()),
            ),
            ("options", Value::List(options)),
            ("attempt", Value::from(attempt)),
            ("max_attempts", Value::from(max_attempts)),
        ])
    }
}

fn numeric_field(label: Text) -> Value {
    Value::object([("label", label.value()), ("input_mode", "numeric".into())])
}

fn option_index(options: &[Opt], id: &str) -> Option<usize> {
    (0..options.len()).find(|i| option_id(*i) == id)
}

fn option_label(option: &Opt) -> Text {
    match option.bar {
        Some(b) => t(
            format!("{} ({} av {} skuggade)", option.label.sv, b.shaded, b.parts),
            format!("{} ({} من {} مظللة)", option.label.ar, b.shaded, b.parts),
        ),
        None => option.label.clone(),
    }
}

fn choose_option() -> Text {
    t("Välj ett av alternativen.", "اختر أحد الخيارات.")
}

fn f(n: i64, d: i64) -> Frac {
    Frac::new(n, d)
}

fn bars(list: &[(i64, i64)]) -> Vec<Bar> {
    list.iter()
        .map(|(parts, shaded)| Bar {
            parts: *parts,
            shaded: *shaded,
        })
        .collect()
}

struct Draft {
    objective: Objective,
    prompt: Text,
    math: Option<String>,
    bars: Vec<Bar>,
    format: Format,
    solution: Text,
    answer: Text,
}

impl Draft {
    fn item(self, id: impl Into<String>, level: u8, hints: Vec<Text>) -> Item {
        Item {
            id: id.into(),
            objective: self.objective,
            level,
            prompt: self.prompt,
            math: self.math,
            bars: self.bars,
            format: self.format,
            hints,
            solution: self.solution,
            answer: self.answer,
        }
    }
}

fn which_number() -> Text {
    t(
        "Vilket tal ska stå i stället för frågetecknet?",
        "ما العدد الذي يجب أن يحل محل علامة الاستفهام؟",
    )
}

fn number_item(
    objective: Objective,
    base: Frac,
    known: Known,
    visual: bool,
    prompt: Text,
    solution: Text,
    bar_list: &[(i64, i64)],
) -> Draft {
    let (math, answer) = match known {
        Known::Denominator(d) => (format!("{base} = ?/{d}"), base.n * d / base.d),
        Known::Numerator(n) => (format!("{base} = {n}/?"), base.d * n / base.n),
    };
    Draft {
        objective,
        prompt,
        math: Some(math),
        bars: bars(bar_list),
        format: Format::Number {
            base,
            known,
            visual,
        },
        solution,
        answer: same(answer.to_string()),
    }
}

/// The initial assessment: two items per objective, testing different
/// dimensions of understanding. Answered once each, without feedback.
pub fn initial_assessment() -> Vec<Item> {
    use Misconception::*;
    use Objective::*;
    let drafts = vec![
        Draft {
            objective: Meaning,
            prompt: t(
                "Vilket påstående om 1/2 och 2/4 stämmer?",
                "أي عبارة صحيحة عن 1/2 و2/4؟",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Choice(vec![
                opt(t(
                    "De är lika stora. De beskriver samma del av en helhet.",
                    "هما متساويان، ويصفان الجزء نفسه من الكل.",
                ))
                .right(),
                opt(t(
                    "2/4 är större, eftersom talen är större.",
                    "2/4 أكبر لأن أعداده أكبر.",
                ))
                .tag(NumbersNotValue),
                opt(t(
                    "1/2 är större, eftersom halvor är större bitar än fjärdedelar.",
                    "1/2 أكبر لأن الأنصاف قطع أكبر من الأرباع.",
                ))
                .tag(PartsNotWhole),
                opt(t(
                    "Det går inte att jämföra bråk med olika nämnare.",
                    "لا يمكن مقارنة كسور مقاماتها مختلفة.",
                )),
            ]),
            solution: t(
                "1/2 = 2/4. Multiplicera täljaren och nämnaren i 1/2 med 2.",
                "1/2 = 2/4. اضرب البسط والمقام في 1/2 في 2.",
            ),
            answer: t("De är lika stora", "هما متساويان"),
        },
        Draft {
            objective: Visual,
            prompt: t(
                "Rektanglarna är lika stora. Är den skuggade delen lika stor i båda?",
                "المستطيلان متساويان في الحجم. هل الجزء المظلل متساوٍ في كليهما؟",
            ),
            math: None,
            bars: bars(&[(4, 3), (8, 6)]),
            format: Format::Choice(vec![
                opt(t("Ja, den är lika stor.", "نعم، هو متساوٍ.")).right(),
                opt(t(
                    "Nej, den nedre är större eftersom fler bitar är skuggade.",
                    "لا، السفلي أكبر لأن عدد القطع المظللة أكثر.",
                ))
                .tag(PartsNotWhole),
                opt(t(
                    "Nej, den övre är större eftersom bitarna är större.",
                    "لا، العلوي أكبر لأن القطع أكبر.",
                ))
                .tag(PartsNotWhole),
            ]),
            solution: t(
                "3/4 = 6/8. Varje fjärdedel är delad i två åttondelar.",
                "3/4 = 6/8. كل ربع مقسوم إلى ثُمنين.",
            ),
            answer: t("Ja, den är lika stor", "نعم، هو متساوٍ"),
        },
        Draft {
            objective: Expand,
            prompt: t(
                "Skriv ett bråk som är lika stort som 3/5, men med andra tal.",
                "اكتب كسرًا يساوي 3/5 لكن بأعداد أخرى.",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Fraction(FractionRule {
                must_differ: true,
                ..FractionRule::equivalent_to(f(3, 5))
            }),
            solution: t(
                "Multiplicera täljaren och nämnaren med samma tal, till exempel 2: 3/5 = 6/10.",
                "اضرب البسط والمقام في العدد نفسه، مثل 2: 3/5 = 6/10.",
            ),
            answer: t("Till exempel 6/10", "مثلًا 6/10"),
        },
        number_item(
            Missing,
            f(2, 3),
            Known::Denominator(12),
            false,
            which_number(),
            t("3 · 4 = 12, så 2 · 4 = 8.", "3 × 4 = 12، إذن 2 × 4 = 8."),
            &[],
        ),
        Draft {
            objective: Simplify,
            prompt: t("Förkorta 6/8 så långt det går.", "اختزل 6/8 إلى أبسط صورة."),
            math: None,
            bars: Vec::new(),
            format: Format::Fraction(FractionRule {
                simplest: true,
                ..FractionRule::equivalent_to(f(6, 8))
            }),
            solution: t(
                "Dividera täljaren och nämnaren med 2: 6/8 = 3/4.",
                "اقسم البسط والمقام على 2: 6/8 = 3/4.",
            ),
            answer: same("3/4"),
        },
        Draft {
            objective: Meaning,
            prompt: t("Är 2/5 och 4/7 lika stora?", "هل 2/5 و4/7 متساويان؟"),
            math: None,
            bars: Vec::new(),
            format: Format::Choice(vec![
                opt(t(
                    "Ja, båda talen har ökat med 2.",
                    "نعم، زاد كلا العددين بمقدار 2.",
                ))
                .tag(Additive),
                opt(t(
                    "Nej, täljaren och nämnaren har inte multiplicerats med samma tal.",
                    "لا، لم يُضرب البسط والمقام في العدد نفسه.",
                ))
                .right(),
                opt(t("Det går inte att avgöra.", "لا يمكن الحكم على ذلك.")),
            ]),
            solution: t(
                "Att lägga till 2 ändrar värdet. 2/5 är mindre än en halv, men 4/7 är mer än en halv.",
                "إضافة 2 تغيّر القيمة. 2/5 أقل من النصف، أما 4/7 فأكبر من النصف.",
            ),
            answer: t("Nej", "لا"),
        },
        number_item(
            Visual,
            f(1, 4),
            Known::Denominator(8),
            true,
            t(
                "Den övre rektangeln har 1/4 skuggad. Den nedre är lika stor men delad i åttondelar. Hur många åttondelar ska skuggas för att det ska bli lika mycket?",
                "المستطيل العلوي مظلل منه 1/4. السفلي بالحجم نفسه لكنه مقسوم إلى أثمان. كم ثُمنًا يجب تظليله ليصبحا متساويين؟",
            ),
            t(
                "Varje fjärdedel motsvarar två åttondelar, så 1/4 = 2/8.",
                "كل ربع يساوي ثُمنين، إذن 1/4 = 2/8.",
            ),
            &[(4, 1), (8, 0)],
        ),
        Draft {
            objective: Expand,
            prompt: t(
                "Markera alla bråk som är lika stora som 2/3.",
                "اختر كل الكسور التي تساوي 2/3.",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Multi(vec![
                frac_opt(f(4, 6)).right(),
                frac_opt(f(3, 4)).tag(Additive),
                frac_opt(f(6, 9)).right(),
                frac_opt(f(2, 6)).tag(OnePartOnly),
                frac_opt(f(4, 5)).tag(Additive),
                frac_opt(f(10, 15)).right(),
            ]),
            solution: t(
                "4/6, 6/9 och 10/15 är förlängningar av 2/3 med 2, 3 och 5.",
                "4/6 و6/9 و10/15 توسيعات للكسر 2/3 بالأعداد 2 و3 و5.",
            ),
            answer: same("4/6, 6/9, 10/15"),
        },
        Draft {
            objective: Simplify,
            prompt: t(
                "Vilket bråk är 12/18 i enklaste form?",
                "ما أبسط صورة للكسر 12/18؟",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Choice(vec![
                frac_opt(f(6, 9)).tag(IncompleteSimplification),
                frac_opt(f(2, 3)).right(),
                frac_opt(f(4, 6)).tag(IncompleteSimplification),
                frac_opt(f(12, 9)).tag(OnePartOnly),
            ]),
            solution: t(
                "Både 12 och 18 går att dela med 6: 12/18 = 2/3.",
                "يمكن قسمة 12 و18 على 6: 12/18 = 2/3.",
            ),
            answer: same("2/3"),
        },
        number_item(
            Missing,
            f(3, 4),
            Known::Numerator(15),
            false,
            which_number(),
            t("3 · 5 = 15, så 4 · 5 = 20.", "3 × 5 = 15، إذن 4 × 5 = 20."),
            &[],
        ),
    ];
    drafts
        .into_iter()
        .enumerate()
        .map(|(i, d)| d.item(format!("D{}", i + 1), 2, Vec::new()))
        .collect()
}

/// The final assessment: different items from the initial assessment, two
/// per objective.
pub fn final_assessment() -> Vec<Item> {
    use Misconception::*;
    use Objective::*;
    let drafts = vec![
        Draft {
            objective: Meaning,
            prompt: t(
                "Lisa äter 3/6 av en pizza. Omar äter 1/2 av en lika stor pizza. Vem äter mest?",
                "تأكل ليزا 3/6 من بيتزا، ويأكل عمر 1/2 من بيتزا بالحجم نفسه. من يأكل أكثر؟",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Choice(vec![
                opt(t(
                    "Lisa, eftersom 3 bitar är fler än 1 bit.",
                    "ليزا، لأن 3 قطع أكثر من قطعة واحدة.",
                ))
                .tag(PartsNotWhole),
                opt(t("De äter lika mycket.", "يأكلان الكمية نفسها.")).right(),
                opt(t(
                    "Lisa, eftersom 3/6 har större tal.",
                    "ليزا، لأن أعداد 3/6 أكبر.",
                ))
                .tag(NumbersNotValue),
                opt(t(
                    "Omar, eftersom halvor är större bitar.",
                    "عمر، لأن الأنصاف قطع أكبر.",
                ))
                .tag(PartsNotWhole),
            ]),
            solution: t(
                "3/6 = 1/2. Dividera täljaren och nämnaren i 3/6 med 3.",
                "3/6 = 1/2. اقسم البسط والمقام في 3/6 على 3.",
            ),
            answer: t("De äter lika mycket", "يأكلان الكمية نفسها"),
        },
        Draft {
            objective: Visual,
            prompt: t(
                "Bilden visar 2/3. Vilket alternativ visar lika mycket?",
                "الشكل يمثل 2/3. أي خيار يمثل القيمة نفسها؟",
            ),
            math: None,
            bars: bars(&[(3, 2)]),
            format: Format::Choice(vec![
                opt(same("A")).with_bar(6, 2).tag(PartsNotWhole),
                opt(same("B")).with_bar(6, 4).right(),
                opt(same("C")).with_bar(5, 4).tag(Additive),
            ]),
            solution: t(
                "2/3 = 4/6: varje tredjedel motsvarar två sjättedelar.",
                "2/3 = 4/6: كل ثلث يساوي سُدسين.",
            ),
            answer: t("B (4 av 6 skuggade)", "B (4 من 6 مظللة)"),
        },
        Draft {
            objective: Expand,
            prompt: t(
                "Förläng 3/4 så att nämnaren blir 20.",
                "وسّع 3/4 بحيث يصبح المقام 20.",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Fraction(FractionRule {
                denominator: Some(20),
                ..FractionRule::equivalent_to(f(3, 4))
            }),
            solution: t(
                "4 · 5 = 20, så 3 · 5 = 15: 3/4 = 15/20.",
                "4 × 5 = 20، إذن 3 × 5 = 15: 3/4 = 15/20.",
            ),
            answer: same("15/20"),
        },
        Draft {
            objective: Simplify,
            prompt: t(
                "Förkorta 18/24 så långt det går.",
                "اختزل 18/24 إلى أبسط صورة.",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Fraction(FractionRule {
                simplest: true,
                ..FractionRule::equivalent_to(f(18, 24))
            }),
            solution: t(
                "Både 18 och 24 går att dela med 6: 18/24 = 3/4.",
                "يمكن قسمة 18 و24 على 6: 18/24 = 3/4.",
            ),
            answer: same("3/4"),
        },
        number_item(
            Missing,
            f(5, 6),
            Known::Denominator(18),
            false,
            which_number(),
            t(
                "6 · 3 = 18, så 5 · 3 = 15.",
                "6 × 3 = 18، إذن 5 × 3 = 15.",
            ),
            &[],
        ),
        Draft {
            objective: Meaning,
            prompt: t(
                "Varför är 2/3 lika med 8/12?",
                "لماذا 2/3 يساوي 8/12؟",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Choice(vec![
                opt(t(
                    "Det är de inte. 8/12 är större eftersom talen är större.",
                    "ليسا متساويين. 8/12 أكبر لأن أعداده أكبر.",
                ))
                .tag(NumbersNotValue),
                opt(t(
                    "Man har lagt till 6 i täljaren och 9 i nämnaren.",
                    "أضيف 6 إلى البسط و9 إلى المقام.",
                )),
                opt(t(
                    "Täljaren och nämnaren har multiplicerats med samma tal, 4, så värdet är detsamma.",
                    "ضُرب البسط والمقام في العدد نفسه 4، لذلك بقيت القيمة نفسها.",
                ))
                .right(),
            ]),
            solution: t(
                "2 · 4 = 8 och 3 · 4 = 12. Att multiplicera med 4/4 = 1 ändrar inte värdet.",
                "2 × 4 = 8 و3 × 4 = 12. الضرب في 4/4 = 1 لا يغيّر القيمة.",
            ),
            answer: t("Samma tal, 4, för båda", "العدد نفسه 4 لكليهما"),
        },
        number_item(
            Visual,
            f(4, 10),
            Known::Denominator(5),
            true,
            t(
                "Den övre rektangeln är delad i tiondelar. Den nedre är lika stor men delad i femtedelar. Hur många femtedelar ska skuggas för att det ska bli lika mycket?",
                "المستطيل العلوي مقسوم إلى أعشار. السفلي بالحجم نفسه لكنه مقسوم إلى أخماس. كم خُمسًا يجب تظليله ليصبحا متساويين؟",
            ),
            t(
                "Två tiondelar motsvarar en femtedel, så 4/10 = 2/5.",
                "كل عُشرين يساويان خُمسًا واحدًا، إذن 4/10 = 2/5.",
            ),
            &[(10, 4), (5, 0)],
        ),
        Draft {
            objective: Expand,
            prompt: t(
                "Markera alla bråk som är lika stora som 3/5.",
                "اختر كل الكسور التي تساوي 3/5.",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Multi(vec![
                frac_opt(f(6, 10)).right(),
                frac_opt(f(5, 7)).tag(Additive),
                frac_opt(f(9, 15)).right(),
                frac_opt(f(3, 10)).tag(OnePartOnly),
                frac_opt(f(12, 20)).right(),
                frac_opt(f(6, 5)).tag(OnePartOnly),
            ]),
            solution: t(
                "6/10, 9/15 och 12/20 är förlängningar av 3/5 med 2, 3 och 4.",
                "6/10 و9/15 و12/20 توسيعات للكسر 3/5 بالأعداد 2 و3 و4.",
            ),
            answer: same("6/10, 9/15, 12/20"),
        },
        Draft {
            objective: Simplify,
            prompt: t(
                "Vilket bråk är 20/30 i enklaste form?",
                "ما أبسط صورة للكسر 20/30؟",
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Choice(vec![
                frac_opt(f(10, 15)).tag(IncompleteSimplification),
                frac_opt(f(4, 6)).tag(IncompleteSimplification),
                frac_opt(f(2, 3)).right(),
                frac_opt(f(20, 3)).tag(OnePartOnly),
            ]),
            solution: t(
                "Både 20 och 30 går att dela med 10: 20/30 = 2/3.",
                "يمكن قسمة 20 و30 على 10: 20/30 = 2/3.",
            ),
            answer: same("2/3"),
        },
        number_item(
            Missing,
            f(4, 10),
            Known::Numerator(2),
            false,
            which_number(),
            t(
                "4 : 2 = 2, så 10 : 2 = 5.",
                "4 ÷ 2 = 2، إذن 10 ÷ 2 = 5.",
            ),
            &[],
        ),
    ];
    drafts
        .into_iter()
        .enumerate()
        .map(|(i, d)| d.item(format!("F{}", i + 1), 2, Vec::new()))
        .collect()
}

/// A random fraction in simplest form with denominator in `2..=max_d`.
fn simple_fraction(rng: &mut Rng, max_d: i64) -> Frac {
    loop {
        let d = rng.range(2, max_d);
        let n = rng.range(1, d - 1);
        if gcd(n, d) == 1 {
            return f(n, d);
        }
    }
}

/// Distinct factors in `lo..=hi`.
fn factors(rng: &mut Rng, count: usize, lo: i64, hi: i64) -> Vec<i64> {
    let mut all: Vec<i64> = (lo..=hi).collect();
    rng.shuffle(&mut all);
    all.truncate(count);
    all.sort_unstable();
    all
}

/// Generates a practice item for `objective` at `level` (1–3). When a
/// misconception is targeted, the item is built so that it can reveal it.
pub fn generate(
    objective: Objective,
    level: u8,
    target: Option<Misconception>,
    id: String,
    rng: &mut Rng,
) -> Item {
    let level = level.clamp(1, 3);
    let (draft, hints) = match objective {
        Objective::Meaning => meaning(level, target, rng),
        Objective::Visual => visual(level, rng),
        Objective::Expand => expand(level, rng),
        Objective::Simplify => simplify(level, rng),
        Objective::Missing => missing(level, rng),
    };
    draft.item(id, level, hints)
}

fn meaning(level: u8, target: Option<Misconception>, rng: &mut Rng) -> (Draft, Vec<Text>) {
    use Misconception::*;
    let b = simple_fraction(rng, 6);
    if level >= 3 {
        let ks = factors(rng, 3, 2, 6);
        let j = rng.range(1, 3);
        let distractor = if rng.range(0, 1) == 0 {
            f(b.n + j, b.d + j)
        } else {
            f(b.n * ks[0], b.d * ks[1])
        };
        let mut options: Vec<Opt> = ks
            .iter()
            .map(|k| frac_opt(b.scale(*k)).tag(NumbersNotValue))
            .collect();
        options.push(frac_opt(distractor).right());
        rng.shuffle(&mut options);
        let draft = Draft {
            objective: Objective::Meaning,
            prompt: t(
                format!("Vilket bråk är INTE lika stort som {b}?"),
                format!("أي كسر لا يساوي {b}؟"),
            ),
            math: None,
            bars: Vec::new(),
            format: Format::Choice(options),
            solution: t(
                format!(
                    "{distractor} är inte lika stort som {b}. De andra är förlängningar av {b} med {}, {} och {}.",
                    ks[0], ks[1], ks[2]
                ),
                format!(
                    "{distractor} لا يساوي {b}. الكسور الأخرى توسيعات للكسر {b} بالأعداد {} و{} و{}.",
                    ks[0], ks[1], ks[2]
                ),
            ),
            answer: same(distractor.to_string()),
        };
        let hints = vec![
            t(
                "Kontrollera varje alternativ: har täljaren och nämnaren multiplicerats med samma tal?",
                "تحقق من كل خيار: هل ضُرب البسط والمقام في العدد نفسه؟",
            ),
            t(
                format!(
                    "Dividera täljaren med {} och nämnaren med {}. Blir det samma tal båda gångerna?",
                    b.n, b.d
                ),
                format!(
                    "اقسم البسط على {} والمقام على {}. هل تحصل على العدد نفسه في المرتين؟",
                    b.n, b.d
                ),
            ),
        ];
        return (draft, hints);
    }

    let k = rng.range(2, if level == 1 { 3 } else { 5 });
    let kind = match target {
        Some(NumbersNotValue) => 0,
        Some(Additive) => 1,
        Some(OnePartOnly) => 2,
        _ => rng.pick(&[0, 0, 1, 2]),
    };
    let j = rng.range(1, 3);
    let (other, equal, tag, solution) = match kind {
        0 => (
            b.scale(k),
            true,
            NumbersNotValue,
            t(
                format!(
                    "Ja. Både täljaren och nämnaren i {b} har multiplicerats med {k}: {b} = {}.",
                    b.scale(k)
                ),
                format!(
                    "نعم. ضُرب البسط والمقام في {b} في {k}: {b} = {}.",
                    b.scale(k)
                ),
            ),
        ),
        1 => (
            f(b.n + j, b.d + j),
            false,
            Additive,
            t(
                format!(
                    "Nej. {j} har lagts till i både täljaren och nämnaren, och det ändrar värdet."
                ),
                format!("لا. أضيف {j} إلى البسط والمقام، وهذا يغيّر القيمة."),
            ),
        ),
        _ => (
            f(b.n * k, b.d),
            false,
            OnePartOnly,
            t(
                format!("Nej. Bara täljaren har multiplicerats med {k}; nämnaren är densamma."),
                format!("لا. ضُرب البسط وحده في {k}، أما المقام فبقي كما هو."),
            ),
        ),
    };
    let yes = opt(t("Ja, de är lika stora.", "نعم، هما متساويان."));
    let no = opt(t("Nej, de är inte lika stora.", "لا، ليسا متساويين."));
    let options = if equal {
        vec![yes.right(), no.tag(tag)]
    } else {
        vec![yes.tag(tag), no.right()]
    };
    let draft = Draft {
        objective: Objective::Meaning,
        prompt: t(
            format!("Är {b} och {other} lika stora?"),
            format!("هل {b} و{other} متساويان؟"),
        ),
        math: None,
        bars: Vec::new(),
        format: Format::Choice(options),
        solution,
        answer: if equal {
            t("Ja", "نعم")
        } else {
            t("Nej", "لا")
        },
    };
    let hints = vec![
        t(
            format!(
                "Finns det ett tal som både täljaren och nämnaren i {b} kan multipliceras med för att bli {other}?"
            ),
            format!("هل يوجد عدد يمكن ضرب بسط {b} ومقامه فيه للحصول على {other}؟"),
        ),
        t(
            format!(
                "Jämför {} → {} och {} → {}. Har båda ändrats genom att multipliceras med samma tal?",
                b.n, other.n, b.d, other.d
            ),
            format!(
                "قارن {} ← {} و{} ← {}. هل تغيّر كلاهما بالضرب في العدد نفسه؟",
                other.n, b.n, other.d, b.d
            ),
        ),
    ];
    (draft, hints)
}

fn visual(level: u8, rng: &mut Rng) -> (Draft, Vec<Text>) {
    let b = simple_fraction(rng, if level == 1 { 4 } else { 6 });
    let k = rng.range(2, if level == 1 { 3 } else { 4 });
    let (n, d, nk, dk) = (b.n, b.d, b.n * k, b.d * k);
    match level {
        1 => {
            let draft = number_item(
                Objective::Visual,
                b,
                Known::Denominator(dk),
                true,
                t(
                    format!(
                        "Den övre rektangeln visar {b}. Den nedre är lika stor men delad i {dk} delar. Hur många av dem ska skuggas för att det ska bli lika mycket?"
                    ),
                    format!(
                        "المستطيل العلوي يمثل {b}. السفلي بالحجم نفسه لكنه مقسوم إلى {dk} أجزاء. كم جزءًا منها يجب تظليله ليصبحا متساويين؟"
                    ),
                ),
                t(
                    format!(
                        "Varje bit i den övre motsvarar {k} bitar i den nedre: {n} · {k} = {nk}, så {b} = {nk}/{dk}."
                    ),
                    format!(
                        "كل قطعة في العلوي تساوي {k} قطع في السفلي: {n} × {k} = {nk}، إذن {b} = {nk}/{dk}."
                    ),
                ),
                &[(d, n), (dk, 0)],
            );
            let hints = vec![
                t(
                    format!("Varje bit i den övre rektangeln motsvarar {k} bitar i den nedre."),
                    format!("كل قطعة في المستطيل العلوي تساوي {k} قطع في السفلي."),
                ),
                t(
                    format!("{n} skuggade bitar · {k} = ?"),
                    format!("{n} قطع مظللة × {k} = ؟"),
                ),
            ];
            (draft, hints)
        }
        2 => {
            let draft = number_item(
                Objective::Visual,
                f(nk, dk),
                Known::Denominator(d),
                true,
                t(
                    format!(
                        "Den övre rektangeln har {nk} av {dk} delar skuggade. Den nedre är lika stor men delad i {d} delar. Hur många av dem ska skuggas för att det ska bli lika mycket?"
                    ),
                    format!(
                        "في المستطيل العلوي {nk} من {dk} أجزاء مظللة. السفلي بالحجم نفسه لكنه مقسوم إلى {d} أجزاء. كم جزءًا منها يجب تظليله ليصبحا متساويين؟"
                    ),
                ),
                t(
                    format!(
                        "{k} små bitar motsvarar en stor bit: {nk} : {k} = {n}, så {nk}/{dk} = {n}/{d}."
                    ),
                    format!(
                        "كل {k} قطع صغيرة تساوي قطعة كبيرة: {nk} ÷ {k} = {n}، إذن {nk}/{dk} = {n}/{d}."
                    ),
                ),
                &[(dk, nk), (d, 0)],
            );
            let hints = vec![
                t(
                    format!("{k} små bitar i den övre rektangeln motsvarar en bit i den nedre."),
                    format!("كل {k} قطع صغيرة في المستطيل العلوي تساوي قطعة واحدة في السفلي."),
                ),
                t(format!("{nk} : {k} = ?"), format!("{nk} ÷ {k} = ؟")),
            ];
            (draft, hints)
        }
        _ => {
            let j = rng.range(1, 2);
            let mut options = vec![
                opt(same("")).with_bar(dk, nk).right(),
                opt(same(""))
                    .with_bar(dk, n)
                    .tag(Misconception::PartsNotWhole),
                opt(same(""))
                    .with_bar(d + j, n + j)
                    .tag(Misconception::Additive),
            ];
            if nk - 1 > n {
                options.push(opt(same("")).with_bar(dk, nk - 1));
            }
            rng.shuffle(&mut options);
            let mut correct_label = String::new();
            for (i, option) in options.iter_mut().enumerate() {
                let label = char::from(b'A' + u8::try_from(i).unwrap_or(0)).to_string();
                if option.correct {
                    correct_label.clone_from(&label);
                }
                option.label = same(label);
            }
            let draft = Draft {
                objective: Objective::Visual,
                prompt: t(
                    format!("Bilden visar {b}. Vilket alternativ visar lika mycket?"),
                    format!("الشكل يمثل {b}. أي خيار يمثل القيمة نفسها؟"),
                ),
                math: None,
                bars: bars(&[(d, n)]),
                format: Format::Choice(options),
                solution: t(
                    format!("{b} = {nk}/{dk}: rätt bild har {nk} av {dk} delar skuggade."),
                    format!("{b} = {nk}/{dk}: الشكل الصحيح فيه {nk} من {dk} أجزاء مظللة."),
                ),
                answer: t(
                    format!("{correct_label} ({nk} av {dk} skuggade)"),
                    format!("{correct_label} ({nk} من {dk} مظللة)"),
                ),
            };
            let hints = vec![
                t(
                    "Jämför hur stor del av hela rektangeln som är skuggad, inte hur många bitar.",
                    "قارن نسبة الجزء المظلل من المستطيل كله، وليس عدد القطع.",
                ),
                t(
                    format!("En rektangel med {dk} delar behöver {n} · {k} skuggade delar."),
                    format!("المستطيل المقسوم إلى {dk} أجزاء يحتاج إلى {n} × {k} أجزاء مظللة."),
                ),
            ];
            (draft, hints)
        }
    }
}

fn expand(level: u8, rng: &mut Rng) -> (Draft, Vec<Text>) {
    use Misconception::*;
    let b = simple_fraction(rng, if level == 1 { 5 } else { 7 });
    let k = rng.range(2, if level == 1 { 4 } else { 6 });
    let (n, d, nk, dk) = (b.n, b.d, b.n * k, b.d * k);
    let solution = t(
        format!("{n} · {k} = {nk} och {d} · {k} = {dk}, så {b} = {nk}/{dk}."),
        format!("{n} × {k} = {nk} و{d} × {k} = {dk}، إذن {b} = {nk}/{dk}."),
    );
    let rule = FractionRule {
        denominator: Some(dk),
        ..FractionRule::equivalent_to(b)
    };
    match level {
        1 => (
            Draft {
                objective: Objective::Expand,
                prompt: t(
                    format!("Förläng {b} med {k}."),
                    format!("وسّع {b} بالعدد {k}."),
                ),
                math: None,
                bars: Vec::new(),
                format: Format::Fraction(rule),
                solution,
                answer: same(format!("{nk}/{dk}")),
            },
            vec![
                t(
                    format!(
                        "Att förlänga med {k} betyder att både täljaren och nämnaren multipliceras med {k}."
                    ),
                    format!("التوسيع بالعدد {k} يعني ضرب البسط والمقام كليهما في {k}."),
                ),
                t(
                    format!("Täljare: {n} · {k} = ?   Nämnare: {d} · {k} = ?"),
                    format!("البسط: {n} × {k} = ؟   المقام: {d} × {k} = ؟"),
                ),
            ],
        ),
        2 => (
            Draft {
                objective: Objective::Expand,
                prompt: t(
                    format!("Förläng {b} så att nämnaren blir {dk}."),
                    format!("وسّع {b} بحيث يصبح المقام {dk}."),
                ),
                math: None,
                bars: Vec::new(),
                format: Format::Fraction(rule),
                solution,
                answer: same(format!("{nk}/{dk}")),
            },
            vec![
                t(
                    format!("Vilket tal ska {d} multipliceras med för att bli {dk}?"),
                    format!("في أي عدد يجب ضرب {d} ليصبح {dk}؟"),
                ),
                t(
                    format!("{d} · {k} = {dk}. Multiplicera täljaren med samma tal."),
                    format!("{d} × {k} = {dk}. اضرب البسط في العدد نفسه."),
                ),
            ],
        ),
        _ => {
            let ks = factors(rng, 3, 2, 7);
            let j = rng.range(1, 3);
            let mut options: Vec<Opt> = ks.iter().map(|k| frac_opt(b.scale(*k)).right()).collect();
            options.push(frac_opt(f(n + j, d + j)).tag(Additive));
            options.push(frac_opt(f(n * ks[0], d)).tag(OnePartOnly));
            options.push(frac_opt(f(n * ks[0], d * (ks[0] + 1))).tag(DifferentFactors));
            rng.shuffle(&mut options);
            let listed = ks
                .iter()
                .map(|k| b.scale(*k).to_string())
                .collect::<Vec<_>>()
                .join(", ");
            (
                Draft {
                    objective: Objective::Expand,
                    prompt: t(
                        format!("Markera alla bråk som är lika stora som {b}."),
                        format!("اختر كل الكسور التي تساوي {b}."),
                    ),
                    math: None,
                    bars: Vec::new(),
                    format: Format::Multi(options),
                    solution: t(
                        format!(
                            "{listed} är förlängningar av {b} med {}, {} och {}.",
                            ks[0], ks[1], ks[2]
                        ),
                        format!(
                            "{listed} توسيعات للكسر {b} بالأعداد {} و{} و{}.",
                            ks[0], ks[1], ks[2]
                        ),
                    ),
                    answer: same(listed.clone()),
                },
                vec![
                    t(
                        "Kontrollera varje bråk: har täljaren och nämnaren multiplicerats med samma tal?",
                        "تحقق من كل كسر: هل ضُرب البسط والمقام في العدد نفسه؟",
                    ),
                    t(
                        format!(
                            "Dividera nämnaren med {d} och täljaren med {n}. Blir det samma tal?"
                        ),
                        format!("اقسم المقام على {d} والبسط على {n}. هل تحصل على العدد نفسه؟"),
                    ),
                ],
            )
        }
    }
}

fn simplify(level: u8, rng: &mut Rng) -> (Draft, Vec<Text>) {
    let b = simple_fraction(rng, if level == 3 { 7 } else { 9 });
    let k = match level {
        1 => rng.pick(&[2, 3, 5]),
        2 => rng.pick(&[2, 3, 5, 7]),
        _ => rng.pick(&[4, 6, 8, 9, 10, 12]),
    };
    let (n, d, nk, dk) = (b.n, b.d, b.n * k, b.d * k);
    let given = f(nk, dk);
    let solution = t(
        format!("{nk} : {k} = {n} och {dk} : {k} = {d}, så {given} = {b}."),
        format!("{nk} ÷ {k} = {n} و{dk} ÷ {k} = {d}، إذن {given} = {b}."),
    );
    let (prompt, rule, hints) = if level == 1 {
        (
            t(
                format!("Förkorta {given} med {k}."),
                format!("اختزل {given} بالعدد {k}."),
            ),
            FractionRule {
                denominator: Some(d),
                ..FractionRule::equivalent_to(given)
            },
            vec![
                t(
                    format!(
                        "Att förkorta med {k} betyder att dividera både täljaren och nämnaren med {k}."
                    ),
                    format!("الاختزال بالعدد {k} يعني قسمة البسط والمقام كليهما على {k}."),
                ),
                t(
                    format!("{nk} : {k} = ?   {dk} : {k} = ?"),
                    format!("{nk} ÷ {k} = ؟   {dk} ÷ {k} = ؟"),
                ),
            ],
        )
    } else {
        (
            t(
                format!("Förkorta {given} så långt det går."),
                format!("اختزل {given} إلى أبسط صورة."),
            ),
            FractionRule {
                simplest: true,
                ..FractionRule::equivalent_to(given)
            },
            vec![
                t(
                    format!(
                        "Vilket tal går både {nk} och {dk} att dela med? Förkorta gärna i flera steg."
                    ),
                    format!(
                        "ما العدد الذي يمكن قسمة {nk} و{dk} عليه؟ يمكنك الاختزال على عدة خطوات."
                    ),
                ),
                t(
                    format!("Det största tal som både {nk} och {dk} går att dela med är {k}."),
                    format!("أكبر عدد يمكن قسمة {nk} و{dk} عليه هو {k}."),
                ),
            ],
        )
    };
    (
        Draft {
            objective: Objective::Simplify,
            prompt,
            math: None,
            bars: Vec::new(),
            format: Format::Fraction(rule),
            solution,
            answer: same(b.to_string()),
        },
        hints,
    )
}

fn missing(level: u8, rng: &mut Rng) -> (Draft, Vec<Text>) {
    let b = simple_fraction(rng, if level == 1 { 6 } else { 9 });
    let k = match level {
        1 => rng.range(2, 3),
        2 => rng.range(3, 6),
        _ => rng.range(4, 9),
    };
    let (n, d, nk, dk) = (b.n, b.d, b.n * k, b.d * k);
    let unknown_numerator = level == 1 || rng.range(0, 1) == 0;

    let (base, known, hints, solution) = match (level, unknown_numerator) {
        (1 | 2, true) => (
            b,
            Known::Denominator(dk),
            vec![
                t(
                    format!("Vad har nämnaren multiplicerats med? {d} · ? = {dk}"),
                    format!("في أي عدد ضُرب المقام؟ {d} × ؟ = {dk}"),
                ),
                t(
                    format!("{d} · {k} = {dk}. Gör samma sak med täljaren."),
                    format!("{d} × {k} = {dk}. افعل الشيء نفسه مع البسط."),
                ),
            ],
            t(
                format!("{d} · {k} = {dk}, så {n} · {k} = {nk}."),
                format!("{d} × {k} = {dk}، إذن {n} × {k} = {nk}."),
            ),
        ),
        (1 | 2, false) => (
            b,
            Known::Numerator(nk),
            vec![
                t(
                    format!("Vad har täljaren multiplicerats med? {n} · ? = {nk}"),
                    format!("في أي عدد ضُرب البسط؟ {n} × ؟ = {nk}"),
                ),
                t(
                    format!("{n} · {k} = {nk}. Gör samma sak med nämnaren."),
                    format!("{n} × {k} = {nk}. افعل الشيء نفسه مع المقام."),
                ),
            ],
            t(
                format!("{n} · {k} = {nk}, så {d} · {k} = {dk}."),
                format!("{n} × {k} = {nk}، إذن {d} × {k} = {dk}."),
            ),
        ),
        (_, true) => (
            f(nk, dk),
            Known::Denominator(d),
            vec![
                t(
                    format!("Vad har nämnaren dividerats med? {dk} : ? = {d}"),
                    format!("على أي عدد قُسم المقام؟ {dk} ÷ ؟ = {d}"),
                ),
                t(
                    format!("{dk} : {k} = {d}. Dividera täljaren med samma tal."),
                    format!("{dk} ÷ {k} = {d}. اقسم البسط على العدد نفسه."),
                ),
            ],
            t(
                format!("{dk} : {k} = {d}, så {nk} : {k} = {n}."),
                format!("{dk} ÷ {k} = {d}، إذن {nk} ÷ {k} = {n}."),
            ),
        ),
        (_, false) => (
            f(nk, dk),
            Known::Numerator(n),
            vec![
                t(
                    format!("Vad har täljaren dividerats med? {nk} : ? = {n}"),
                    format!("على أي عدد قُسم البسط؟ {nk} ÷ ؟ = {n}"),
                ),
                t(
                    format!("{nk} : {k} = {n}. Dividera nämnaren med samma tal."),
                    format!("{nk} ÷ {k} = {n}. اقسم المقام على العدد نفسه."),
                ),
            ],
            t(
                format!("{nk} : {k} = {n}, så {dk} : {k} = {d}."),
                format!("{nk} ÷ {k} = {n}، إذن {dk} ÷ {k} = {d}."),
            ),
        ),
    };
    let draft = number_item(
        Objective::Missing,
        base,
        known,
        false,
        which_number(),
        solution,
        &[],
    );
    (draft, hints)
}

/// The correct answer to an item, in the format `Item::evaluate` accepts.
#[cfg(test)]
pub fn correct_answer(item: &Item) -> String {
    match &item.format {
        Format::Choice(options) => option_id(options.iter().position(|o| o.correct).unwrap()),
        Format::Multi(options) => options
            .iter()
            .enumerate()
            .filter(|(_, o)| o.correct)
            .map(|(i, _)| option_id(i))
            .collect::<Vec<_>>()
            .join(","),
        Format::Fraction(rule) => {
            let target = if rule.simplest {
                rule.base.simplest()
            } else if let Some(d) = rule.denominator {
                f(rule.base.n * d / rule.base.d, d)
            } else {
                rule.base.scale(2)
            };
            target.to_string()
        }
        Format::Number { base, known, .. } => match known {
            Known::Denominator(d) => (base.n * d / base.d).to_string(),
            Known::Numerator(n) => (base.d * n / base.n).to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_generated(seed: u64) -> Vec<Item> {
        let mut rng = Rng::seeded(seed);
        let mut items = Vec::new();
        for objective in Objective::ALL {
            for level in 1..=3 {
                for i in 0..20 {
                    items.push(generate(objective, level, None, format!("P{i}"), &mut rng));
                }
            }
        }
        items
    }

    #[test]
    fn assessments_cover_every_objective_twice_with_different_items() {
        let initial = initial_assessment();
        let fin = final_assessment();
        for objective in Objective::ALL {
            assert_eq!(
                initial.iter().filter(|i| i.objective == objective).count(),
                2
            );
            assert_eq!(fin.iter().filter(|i| i.objective == objective).count(), 2);
        }
        for item in &initial {
            assert!(
                fin.iter()
                    .all(|other| other.prompt != item.prompt || other.math != item.math),
                "final assessment repeats {}",
                item.id
            );
        }
    }

    #[test]
    fn every_item_accepts_its_correct_answer() {
        let mut items = initial_assessment();
        items.extend(final_assessment());
        items.extend(all_generated(7));
        for item in &items {
            let answer = correct_answer(item);
            let (check, _) = item.evaluate(&answer).unwrap();
            assert!(
                check.correct,
                "{} rejected {answer}: {:?}",
                item.id, item.prompt.sv
            );
        }
    }

    #[test]
    fn generated_items_are_well_formed() {
        for item in all_generated(11) {
            if let Format::Choice(options) = &item.format {
                assert_eq!(options.iter().filter(|o| o.correct).count(), 1);
            }
            if let Format::Fraction(rule) = &item.format {
                assert!(rule.base.n > 0 && rule.base.n < rule.base.d);
            }
            assert_eq!(item.hints.len(), 2, "{} needs two hints", item.id);
            assert!(!item.exposes().is_empty());
        }
    }

    #[test]
    fn wrong_answers_reveal_misconceptions() {
        let initial = initial_assessment();
        let by_id = |id: &str| initial.iter().find(|i| i.id == id).unwrap();

        // D4: 2/3 = ?/12. Adding 9 to both terms gives 11.
        let (check, _) = by_id("D4").evaluate("11").unwrap();
        assert_eq!(check.misconception, Some(Misconception::Additive));
        // D7 (visual): 1/4 = ?/8. Shading 1 eighth counts parts.
        let (check, _) = by_id("D7").evaluate("1").unwrap();
        assert_eq!(check.misconception, Some(Misconception::PartsNotWhole));
        // D5: answering 6/4 changes only the denominator.
        let (check, _) = by_id("D5").evaluate("6/4").unwrap();
        assert_eq!(check.misconception, Some(Misconception::OnePartOnly));
        // D8: selecting 3/4 as equal to 2/3.
        let (check, _) = by_id("D8").evaluate("a,b").unwrap();
        assert_eq!(check.misconception, Some(Misconception::Additive));
    }

    #[test]
    fn unreadable_answers_are_rejected_without_judgement() {
        let initial = initial_assessment();
        assert!(initial[0].evaluate("z").is_err());
        assert!(initial[2].evaluate("six tenths").is_err());
        assert!(initial[3].evaluate("8.5").is_err());
        assert!(initial[7].evaluate("").is_err());
        let d10 = initial.iter().find(|i| i.id == "D10").unwrap();
        assert!(d10.evaluate("0").is_err());
    }

    #[test]
    fn student_facing_value_hides_answers() {
        for item in initial_assessment() {
            let json = item.value(1, 1).to_json();
            assert!(!json.contains("correct"), "{json}");
            assert!(!json.contains("solution"), "{json}");
        }
    }
}
