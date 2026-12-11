//! The Mathematics Engine's model of one student working through the topic,
//! and the teaching decisions made from it.
//!
//! Sequence: initial assessment → personalized lesson → adaptive practice →
//! final assessment → mastery report. Practice adapts to the evidence:
//! objectives start at a level set by the initial assessment, rise after
//! repeated first-try success, fall after failure, and identified
//! misconceptions are targeted with dedicated items and explanations.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use matara_core::contracts::{
    Assessment, AssessmentOutcome, EvidenceRef, MasteryResult, MasteryStatus,
};
use matara_core::session::protocol;
use matara_core::value::Value;

use crate::fraction::Check;
use crate::items::{self, Item, Rng};
use crate::text::{Text, t};
use crate::topic::{self, Misconception, Objective, text_block};

/// Attempts per practice item before the solution is shown.
pub const PRACTICE_ATTEMPTS: u8 = 3;
/// Upper bound on practice items, so practice always ends.
pub const MAX_PRACTICE_ITEMS: usize = 24;
/// Targeted items per misconception before practice moves on regardless.
const MAX_TARGETED_ITEMS: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Initial,
    Lesson,
    Practice,
    Final,
    Complete,
}

impl Phase {
    pub fn id(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Lesson => "lesson",
            Self::Practice => "practice",
            Self::Final => "final",
            Self::Complete => "complete",
        }
    }

    fn label(self) -> Text {
        match self {
            Self::Initial => t("Kartläggning", "التقييم الأولي"),
            Self::Lesson => t("Lektion", "الدرس"),
            Self::Practice => t("Övning", "التدريب"),
            Self::Final => t("Slutprov", "التقييم النهائي"),
            Self::Complete => t("Resultat", "النتيجة"),
        }
    }
}

#[derive(Debug, Clone)]
struct Active {
    item: Item,
    phase: Phase,
    wrong_attempts: u8,
    misconceptions: BTreeSet<Misconception>,
    retry_feedback: Option<Value>,
}

impl Active {
    fn new(item: Item, phase: Phase) -> Self {
        Self {
            item,
            phase,
            wrong_attempts: 0,
            misconceptions: BTreeSet::new(),
            retry_feedback: None,
        }
    }
}

#[derive(Debug, Clone)]
enum Screen {
    Intro,
    Question(Box<Active>),
    InitialSummary,
    Lesson,
    Explanation(Misconception),
    PracticeSummary,
    Complete,
}

/// One answered item: the evidence behind every later decision.
#[derive(Debug, Clone)]
pub struct Response {
    pub item: Item,
    pub phase: Phase,
    pub answer: Text,
    pub correct: bool,
    pub attempts: u8,
    pub misconceptions: BTreeSet<Misconception>,
    pub assessment: Assessment,
}

#[derive(Debug, Clone, Default)]
struct ObjectiveState {
    level: u8,
    streak: u8,
    /// First-try successes in a row needed to finish practice.
    required: u8,
    done: bool,
    practiced: u32,
}

#[derive(Debug, Clone, Default)]
struct MisconceptionState {
    initial: u32,
    practice: u32,
    final_count: u32,
    since_explained: u32,
    explained: bool,
    resolved: bool,
    last_seen: u64,
    targeted: u32,
}

pub struct Learner {
    session: String,
    student: String,
    grade: u8,
    rng: Rng,
    screen: Screen,
    initial_items: Vec<Item>,
    final_items: Vec<Item>,
    responses: Vec<Response>,
    objectives: BTreeMap<Objective, ObjectiveState>,
    misconceptions: BTreeMap<Misconception, MisconceptionState>,
    pending_explanations: VecDeque<Misconception>,
    practice_count: usize,
    last_objective: Option<Objective>,
    last_targeted: bool,
    capped: bool,
    clock: u64,
}

impl Learner {
    pub fn new(session: String, student: String, grade: u8, seed: u64) -> Self {
        Self {
            session,
            student,
            grade,
            rng: Rng::seeded(seed),
            screen: Screen::Intro,
            initial_items: items::initial_assessment(),
            final_items: items::final_assessment(),
            responses: Vec::new(),
            objectives: Objective::ALL
                .iter()
                .map(|o| (*o, ObjectiveState::default()))
                .collect(),
            misconceptions: BTreeMap::new(),
            pending_explanations: VecDeque::new(),
            practice_count: 0,
            last_objective: None,
            last_targeted: false,
            capped: false,
            clock: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        match &self.screen {
            Screen::Intro | Screen::InitialSummary => Phase::Initial,
            Screen::Question(active) => active.phase,
            Screen::Lesson => Phase::Lesson,
            Screen::Explanation(_) | Screen::PracticeSummary => Phase::Practice,
            Screen::Complete => Phase::Complete,
        }
    }

    /// The item currently waiting for an answer, if any.
    #[cfg(test)]
    pub fn open_item(&self) -> Option<&Item> {
        match &self.screen {
            Screen::Question(active) => Some(&active.item),
            _ => None,
        }
    }

    /// The current activity, as shown to the student.
    pub fn current(&self) -> Value {
        let mut fields = vec![
            ("phase", Value::from(self.phase().id())),
            ("phase_label", self.phase().label().value()),
            ("journey", self.journey()),
            ("progress", self.progress()),
            ("metrics", self.assessment_metrics()),
            (
                "scores",
                Value::object([
                    ("initial", self.assessment_score(Phase::Initial)),
                    ("final", self.assessment_score(Phase::Final)),
                ]),
            ),
            ("student", Value::from(self.student.as_str())),
            ("topic", topic::title().value()),
            (
                protocol::COMPLETE,
                Value::from(matches!(self.screen, Screen::Complete)),
            ),
        ];
        fields.extend(self.screen_fields());
        if let Screen::Question(active) = &self.screen {
            if let Some(feedback) = &active.retry_feedback {
                fields.push(("feedback", feedback.clone()));
            }
        }
        Value::object(fields)
    }

    /// Moves past a non-question activity.
    pub fn advance(&mut self) -> Result<Value, String> {
        self.screen = match self.screen {
            Screen::Intro => Screen::Question(Box::new(Active::new(
                self.initial_items[0].clone(),
                Phase::Initial,
            ))),
            Screen::InitialSummary => Screen::Lesson,
            Screen::Lesson | Screen::Explanation(_) => self.next_practice_screen(),
            Screen::PracticeSummary => Screen::Question(Box::new(Active::new(
                self.final_items[0].clone(),
                Phase::Final,
            ))),
            Screen::Question(_) => return Err("answer the current question first".into()),
            Screen::Complete => return Err("the session is already complete".into()),
        };
        Ok(self.current())
    }

    /// Evaluates an answer to the open item and decides what happens next.
    pub fn respond(&mut self, item_id: &str, answer: &str) -> Result<Value, String> {
        let evaluated = match &self.screen {
            Screen::Question(active) if active.item.id == item_id => active.item.evaluate(answer),
            Screen::Question(_) => {
                return Err(format!("item `{item_id}` is not the current question"));
            }
            _ => return Err("there is no open question".into()),
        };
        let (check, shown) = match evaluated {
            Ok(result) => result,
            Err(message) => {
                let feedback =
                    Value::object([("invalid", Value::from(true)), ("message", message.value())]);
                return Ok(self.with_feedback(feedback));
            }
        };
        let Screen::Question(mut active) = std::mem::replace(&mut self.screen, Screen::Complete)
        else {
            return Err("there is no open question".into());
        };

        let feedback = if active.phase == Phase::Practice {
            self.practice_answer(&mut active, &check, shown)
        } else {
            self.assessment_answer(&active, &check, shown);
            Value::object([("recorded", Value::from(true))])
        };
        Ok(self.with_feedback(feedback))
    }

    fn with_feedback(&self, feedback: Value) -> Value {
        let mut value = self.current();
        if let Value::Map(map) = &mut value {
            map.insert("feedback".into(), feedback);
        }
        value
    }

    /// Initial and final assessment: one attempt, recorded without feedback.
    fn assessment_answer(&mut self, active: &Active, check: &Check, shown: Text) {
        let misconceptions: BTreeSet<_> = check.misconception.into_iter().collect();
        for m in &misconceptions {
            let state = self.observe(*m);
            if active.phase == Phase::Initial {
                state.initial += 1;
            } else {
                state.final_count += 1;
            }
        }
        self.record(active, check.correct, 1, misconceptions, shown);

        let answered = self.count(active.phase);
        let items = if active.phase == Phase::Initial {
            &self.initial_items
        } else {
            &self.final_items
        };
        self.screen = match items.get(answered) {
            Some(next) => Screen::Question(Box::new(Active::new(next.clone(), active.phase))),
            None if active.phase == Phase::Initial => {
                self.plan_practice();
                Screen::InitialSummary
            }
            None => Screen::Complete,
        };
    }

    /// Practice: immediate feedback, hints, and up to three attempts.
    fn practice_answer(&mut self, active: &mut Active, check: &Check, shown: Text) -> Value {
        let item = active.item.clone();
        if check.correct {
            let first_try = active.wrong_attempts == 0;
            self.record(
                active,
                true,
                active.wrong_attempts + 1,
                active.misconceptions.clone(),
                shown,
            );
            self.finish_practice_item(&item, first_try, false);
            self.screen = self.next_practice_screen();
            let message = if first_try {
                t("Rätt!", "إجابة صحيحة!")
            } else {
                t(
                    "Rätt! Bra att du inte gav upp.",
                    "إجابة صحيحة! أحسنت لأنك لم تستسلم.",
                )
            };
            return Value::object([
                ("correct", Value::from(true)),
                ("message", message.value()),
                ("solution", item.solution.value()),
            ]);
        }

        active.wrong_attempts += 1;
        if let Some(m) = check.misconception {
            if active.misconceptions.insert(m) {
                self.observe_in_practice(m);
            }
        }
        let mut fields = vec![
            ("correct", Value::from(false)),
            ("message", t("Inte riktigt.", "ليست صحيحة تمامًا.").value()),
            ("why", check.why.as_ref().map(Text::value).into()),
            (
                "misconception",
                check.misconception.map(Misconception::value).into(),
            ),
        ];
        if active.wrong_attempts < PRACTICE_ATTEMPTS {
            let hint = item
                .hints
                .get(usize::from(active.wrong_attempts - 1))
                .map(Text::value);
            fields.extend([
                ("retry", Value::from(true)),
                ("hint", hint.into()),
                (
                    "attempts_left",
                    Value::from(PRACTICE_ATTEMPTS - active.wrong_attempts),
                ),
            ]);
            let feedback = Value::object(fields);
            active.retry_feedback = Some(feedback.clone());
            self.screen = Screen::Question(Box::new(active.clone()));
            return feedback;
        } else {
            self.record(
                active,
                false,
                active.wrong_attempts,
                active.misconceptions.clone(),
                shown,
            );
            self.finish_practice_item(&item, false, true);
            self.screen = self.next_practice_screen();
            fields.extend([
                ("retry", Value::from(false)),
                ("solution", item.solution.value()),
                ("answer", item.answer.value()),
            ]);
        }
        Value::object(fields)
    }

    fn record(
        &mut self,
        active: &Active,
        correct: bool,
        attempts: u8,
        misconceptions: BTreeSet<Misconception>,
        answer: Text,
    ) {
        let evidence = EvidenceRef::new(format!(
            "{}/{}/{}",
            self.session,
            active.phase.id(),
            active.item.id
        ))
        .expect("evidence references are non-empty");
        let outcome = match (correct, attempts) {
            (true, 1) => AssessmentOutcome::Met,
            (true, _) => AssessmentOutcome::PartiallyMet,
            (false, _) => AssessmentOutcome::NotMet,
        };
        let mut assessment = Assessment::new(active.item.objective.reference(), evidence, outcome);
        if let Some(m) = misconceptions.first() {
            assessment = assessment
                .with_feedback(m.name().sv)
                .expect("misconception names are non-empty");
        }
        self.responses.push(Response {
            item: active.item.clone(),
            phase: active.phase,
            answer,
            correct,
            attempts,
            misconceptions,
            assessment,
        });
    }

    fn observe(&mut self, m: Misconception) -> &mut MisconceptionState {
        self.clock += 1;
        let state = self.misconceptions.entry(m).or_default();
        state.resolved = false;
        state.last_seen = self.clock;
        state
    }

    /// A misconception seen again in practice gets a targeted explanation
    /// when it is repeated: seen before in the initial assessment, or twice
    /// since the last explanation.
    fn observe_in_practice(&mut self, m: Misconception) {
        let state = self.observe(m);
        state.practice += 1;
        state.since_explained += 1;
        let repeated = state.since_explained >= 2 || (!state.explained && state.initial > 0);
        if repeated {
            state.since_explained = 0;
            state.explained = true;
            if !self.pending_explanations.contains(&m) {
                self.pending_explanations.push_back(m);
            }
        }
    }

    /// Sets each objective's starting level from the initial assessment.
    fn plan_practice(&mut self) {
        for objective in Objective::ALL {
            let correct = self
                .responses
                .iter()
                .filter(|r| r.phase == Phase::Initial && r.item.objective == objective && r.correct)
                .count();
            let state = self.objectives.entry(objective).or_default();
            state.level = u8::try_from(correct + 1).unwrap_or(3).min(3);
            state.required = if correct >= 2 { 1 } else { 2 };
        }
    }

    fn finish_practice_item(&mut self, item: &Item, first_try: bool, revealed: bool) {
        self.practice_count += 1;
        self.last_objective = Some(item.objective);
        let state = self.objectives.entry(item.objective).or_default();
        state.practiced += 1;
        if first_try {
            state.streak += 1;
        } else {
            state.streak = 0;
            if revealed {
                state.level = state.level.saturating_sub(1).max(1);
            }
        }
        if state.streak >= state.required && state.level >= 2 {
            state.done = true;
        } else if state.streak >= 2 && state.level < 3 {
            state.level += 1;
            state.streak = 0;
        }
        if first_try {
            for m in item.exposes() {
                if let Some(state) = self.misconceptions.get_mut(&m) {
                    state.resolved = true;
                }
            }
        }
    }

    /// The adaptive core: chooses the next practice activity from the
    /// evidence collected so far.
    fn next_practice_screen(&mut self) -> Screen {
        if let Some(m) = self.pending_explanations.pop_front() {
            return Screen::Explanation(m);
        }
        if self.practice_count >= MAX_PRACTICE_ITEMS {
            self.capped = true;
            return Screen::PracticeSummary;
        }

        // Targeted items alternate with regular practice while objectives
        // remain, so every objective is still practiced.
        let objectives_left = self.objectives.values().any(|s| !s.done);
        let active_misconception = if self.last_targeted && objectives_left {
            None
        } else {
            self.misconceptions
                .iter()
                .filter(|(_, s)| !s.resolved && s.targeted < MAX_TARGETED_ITEMS)
                .max_by_key(|(_, s)| s.last_seen)
                .map(|(m, _)| *m)
        };
        self.last_targeted = active_misconception.is_some();
        if let Some(m) = active_misconception {
            self.misconceptions.entry(m).or_default().targeted += 1;
        }

        let (objective, level, target) = if let Some(m) = active_misconception {
            let objective = m.target();
            let level = self.objectives[&objective].level.max(1);
            let level = match m {
                Misconception::OnePartOnly => 1,
                Misconception::DifferentFactors => 2,
                Misconception::IncompleteSimplification => 3,
                Misconception::PartsNotWhole => level,
                _ => level.min(2),
            };
            (objective, level, Some(m))
        } else {
            let candidates: Vec<Objective> = Objective::ALL
                .into_iter()
                .filter(|o| !self.objectives[o].done)
                .collect();
            let preferred: Vec<Objective> = candidates
                .iter()
                .copied()
                .filter(|o| Some(*o) != self.last_objective)
                .collect();
            let pool = if preferred.is_empty() {
                &candidates
            } else {
                &preferred
            };
            // Least-practiced first so no objective is starved; among those,
            // the weakest (lowest level) first.
            let Some(objective) = pool.iter().copied().min_by_key(|o| {
                let s = &self.objectives[o];
                (s.practiced, s.level, s.streak)
            }) else {
                return Screen::PracticeSummary;
            };
            (objective, self.objectives[&objective].level.max(1), None)
        };

        let id = format!("P{}", self.practice_count + 1);
        let item = items::generate(objective, level, target, id, &mut self.rng);
        Screen::Question(Box::new(Active::new(item, Phase::Practice)))
    }

    fn count(&self, phase: Phase) -> usize {
        self.responses.iter().filter(|r| r.phase == phase).count()
    }

    fn journey(&self) -> Value {
        let current = self.phase();
        Value::List(
            [
                Phase::Initial,
                Phase::Lesson,
                Phase::Practice,
                Phase::Final,
                Phase::Complete,
            ]
            .iter()
            .map(|phase| {
                let state = match phase.cmp(&current) {
                    std::cmp::Ordering::Less => "done",
                    std::cmp::Ordering::Equal => "current",
                    std::cmp::Ordering::Greater => "todo",
                };
                Value::object([
                    ("id", Value::from(phase.id())),
                    ("label", phase.label().value()),
                    ("state", Value::from(state)),
                ])
            })
            .collect(),
        )
    }

    fn progress(&self) -> Value {
        let done_objectives = self.objectives.values().filter(|s| s.done).count();
        let (done, total) = match self.phase() {
            Phase::Initial => (self.count(Phase::Initial), self.initial_items.len()),
            Phase::Lesson => (0, 1),
            Phase::Practice => (done_objectives, Objective::ALL.len()),
            Phase::Final => (self.count(Phase::Final), self.final_items.len()),
            Phase::Complete => (1, 1),
        };
        let label = match self.phase() {
            Phase::Initial | Phase::Final if matches!(self.screen, Screen::Question(_)) => t(
                format!("Fråga {} av {total}", done + 1),
                format!("السؤال {} من {total}", done + 1),
            ),
            Phase::Initial | Phase::Final => t(
                format!("{done} av {total} besvarade"),
                format!("أُجيب عن {done} من {total}"),
            ),
            Phase::Practice => t(
                format!(
                    "{done} av {total} mål klara · {} uppgifter",
                    self.practice_count
                ),
                format!(
                    "{done} من {total} أهداف مكتملة · {} تمرينًا",
                    self.practice_count
                ),
            ),
            _ => self.phase().label(),
        };
        Value::object([
            ("done", Value::from(done)),
            ("total", Value::from(total)),
            ("label", label.value()),
            ("show_bar", Value::from(self.phase() != Phase::Lesson)),
            ("practice_items", Value::from(self.practice_count)),
        ])
    }

    fn assessment_metrics(&self) -> Value {
        Value::List(
            [Phase::Initial, Phase::Final]
                .into_iter()
                .map(|phase| {
                    Value::object([
                        ("label", phase.label().value()),
                        ("score", self.assessment_score(phase)),
                    ])
                })
                .collect(),
        )
    }

    fn screen_fields(&self) -> Vec<(&'static str, Value)> {
        match &self.screen {
            Screen::Intro => vec![
                ("kind", Value::from("info")),
                (
                    "title",
                    t(
                        format!("Välkommen, {}!", self.student),
                        format!("مرحبًا، {}!", self.student),
                    )
                    .value(),
                ),
                (
                    "blocks",
                    Value::List(vec![
                        text_block(t(
                            "Först gör du en kort kartläggning med 10 frågor. Den visar vad du redan kan om likvärdiga bråk, så att lektionen och övningarna kan anpassas efter dig. Du får inte veta svaren under kartläggningen. Svara så gott du kan.",
                            "ستبدأ أولًا بتقييم قصير من 10 أسئلة. يُظهر ما تعرفه مسبقًا عن الكسور المتكافئة، حتى يُعدّ الدرس والتمارين وفق مستواك. لن تُعرض عليك الإجابات أثناء التقييم. أجب قدر استطاعتك.",
                        )),
                        text_block(self.grade_note()),
                    ]),
                ),
                (
                    "objectives",
                    Value::List(Objective::ALL.iter().map(|o| o.value()).collect()),
                ),
                ("curriculum", topic::curriculum()),
                (
                    "action",
                    t("Starta kartläggningen", "ابدأ التقييم الأولي").value(),
                ),
            ],
            Screen::Question(active) => {
                let max = if active.phase == Phase::Practice {
                    PRACTICE_ATTEMPTS
                } else {
                    1
                };
                vec![
                    ("kind", Value::from("question")),
                    ("item", active.item.value(active.wrong_attempts + 1, max)),
                ]
            }
            Screen::InitialSummary => self.initial_summary(),
            Screen::Lesson => {
                let focus: BTreeSet<Objective> = Objective::ALL
                    .into_iter()
                    .filter(|o| self.objectives[o].level < 3)
                    .collect();
                let seen: Vec<Misconception> = self.misconceptions.keys().copied().collect();
                vec![
                    ("kind", Value::from("lesson")),
                    ("lesson", topic::lesson(&focus, &seen)),
                    ("action", t("Börja öva", "ابدأ التدريب").value()),
                ]
            }
            Screen::Explanation(m) => vec![
                ("kind", Value::from("explanation")),
                ("misconception", m.value()),
                (
                    "text",
                    t(
                        "Det här misstaget har kommit tillbaka. Läs förklaringen noga. Nästa uppgift tränar just detta.",
                        "تكرر هذا الخطأ. اقرأ الشرح بعناية؛ فالتمرين التالي يدرّبك على هذه النقطة بالذات.",
                    )
                    .value(),
                ),
                ("action", t("Fortsätt öva", "تابع التدريب").value()),
            ],
            Screen::PracticeSummary => {
                let practice: Vec<&Response> = self
                    .responses
                    .iter()
                    .filter(|r| r.phase == Phase::Practice)
                    .collect();
                let first = practice.iter().filter(|r| r.correct && r.attempts == 1).count();
                let mut blocks = vec![text_block(t(
                    format!(
                        "Du gjorde {} övningsuppgifter och fick {} rätt på första försöket. Nu kommer slutprovet: 10 nya frågor, ett försök per fråga, inga ledtrådar.",
                        practice.len(),
                        first
                    ),
                    format!(
                        "حللت {} تمرينًا، منها {} صحيحة من المحاولة الأولى. الآن التقييم النهائي: 10 أسئلة جديدة، محاولة واحدة لكل سؤال، بدون تلميحات.",
                        practice.len(),
                        first
                    ),
                ))];
                if self.capped {
                    blocks.push(text_block(t(
                        "Övningen avslutades efter maximalt antal uppgifter, fast alla mål inte var klara. Resultatet visar vad du behöver öva mer på.",
                        "انتهى التدريب بعد الحد الأقصى من التمارين رغم أن بعض الأهداف لم تكتمل. ستُظهر النتيجة ما تحتاج إلى التدرب عليه أكثر.",
                    )));
                }
                vec![
                    ("kind", Value::from("info")),
                    ("title", t("Övningen är klar", "انتهى التدريب").value()),
                    ("blocks", Value::List(blocks)),
                    ("action", t("Starta slutprovet", "ابدأ التقييم النهائي").value()),
                ]
            }
            Screen::Complete => vec![
                ("kind", Value::from("complete")),
                (
                    "title",
                    t("Slutprovet är klart", "انتهى التقييم النهائي").value(),
                ),
            ],
        }
    }

    fn grade_note(&self) -> Text {
        if self.grade == topic::TARGET_GRADE {
            t(
                "Ämnet är anpassat för årskurs 6.",
                "الموضوع مُعدّ للصف السادس.",
            )
        } else {
            t(
                format!(
                    "Ämnet är anpassat för årskurs 6. Du angav årskurs {}, så en del kan kännas lättare eller svårare.",
                    self.grade
                ),
                format!(
                    "الموضوع مُعدّ للصف السادس. لقد اخترت الصف {}، لذا قد يبدو بعضه أسهل أو أصعب.",
                    self.grade
                ),
            )
        }
    }

    fn initial_summary(&self) -> Vec<(&'static str, Value)> {
        let results = Objective::ALL
            .iter()
            .map(|o| {
                let (correct, total) = self.score(Phase::Initial, *o);
                let (status, label) = if correct == total {
                    ("secure", t("Visar redan förståelse", "يُظهر فهمًا مسبقًا"))
                } else if correct > 0 {
                    ("partial", t("Delvis", "جزئيًا"))
                } else {
                    ("practice", t("Behöver övas", "يحتاج إلى تدريب"))
                };
                Value::object([
                    ("objective", o.value()),
                    ("correct", Value::from(correct)),
                    ("total", Value::from(total)),
                    ("status", Value::from(status)),
                    ("label", label.value()),
                ])
            })
            .collect();
        let (correct, total) = self.total(Phase::Initial);
        vec![
            ("kind", Value::from("summary")),
            (
                "title",
                t(
                    format!("Kartläggningen är klar: {correct} av {total} rätt"),
                    format!("انتهى التقييم الأولي: {correct} من {total} صحيحة"),
                )
                .value(),
            ),
            ("results", Value::List(results)),
            (
                "misconceptions",
                Value::List(self.misconceptions.keys().map(|m| m.value()).collect()),
            ),
            (
                "text",
                t(
                    "Lektionen och övningarna anpassas efter det här resultatet. Det du redan kan får du svårare utmaningar i, och det du behöver öva på tränar du mer.",
                    "سيُعدّ الدرس والتمارين وفق هذه النتيجة: تحديات أصعب فيما تتقنه، وتدريب أكثر فيما تحتاج إليه.",
                )
                .value(),
            ),
            ("action", t("Till lektionen", "إلى الدرس").value()),
        ]
    }

    fn score(&self, phase: Phase, objective: Objective) -> (usize, usize) {
        let rs: Vec<&Response> = self
            .responses
            .iter()
            .filter(|r| r.phase == phase && r.item.objective == objective)
            .collect();
        (rs.iter().filter(|r| r.correct).count(), rs.len())
    }

    /// Completion and correctness of an assessment, kept apart. `correct`
    /// is withheld (null) until every item is answered, so a running score
    /// never acts as feedback during the assessment.
    fn assessment_score(&self, phase: Phase) -> Value {
        let total = if phase == Phase::Initial {
            self.initial_items.len()
        } else {
            self.final_items.len()
        };
        let (correct, answered) = self.total(phase);
        Value::object([
            ("answered", Value::from(answered)),
            ("total", Value::from(total)),
            (
                "correct",
                (answered == total).then_some(Value::from(correct)).into(),
            ),
        ])
    }

    fn total(&self, phase: Phase) -> (usize, usize) {
        let rs: Vec<&Response> = self.responses.iter().filter(|r| r.phase == phase).collect();
        (rs.iter().filter(|r| r.correct).count(), rs.len())
    }

    /// Builds the mastery report from the recorded evidence.
    pub fn report(&self) -> Result<Value, String> {
        if !matches!(self.screen, Screen::Complete) {
            return Err("the final assessment is not finished".into());
        }

        let mut rows = Vec::new();
        let mut mastery_results = Vec::new();
        let mut statuses = Vec::new();
        for objective in Objective::ALL {
            let result = self.mastery(objective);
            statuses.push((objective, result.status()));
            rows.push(self.objective_row(objective, &result));
            mastery_results.push(Value::from(&result));
        }

        let mastered: Vec<Objective> = statuses
            .iter()
            .filter(|(_, s)| *s == MasteryStatus::Mastered)
            .map(|(o, _)| *o)
            .collect();
        let not_mastered: Vec<Objective> = statuses
            .iter()
            .filter(|(_, s)| *s != MasteryStatus::Mastered)
            .map(|(o, _)| *o)
            .collect();
        let developing = statuses
            .iter()
            .filter(|(_, s)| *s == MasteryStatus::Developing)
            .count();
        let overall = if not_mastered.is_empty() {
            MasteryStatus::Mastered
        } else if mastered.len() + developing >= 3 {
            MasteryStatus::Developing
        } else {
            MasteryStatus::NotMastered
        };

        let persisting: Vec<Misconception> = self
            .misconceptions
            .iter()
            .filter(|(_, s)| s.final_count > 0)
            .map(|(m, _)| *m)
            .collect();
        let misconceptions = self
            .misconceptions
            .iter()
            .map(|(m, s)| {
                let (status, label) = if s.final_count > 0 && s.initial + s.practice == 0 {
                    (
                        "seen-in-final",
                        t("Syntes på slutprovet", "ظهر في التقييم النهائي"),
                    )
                } else if s.final_count > 0 {
                    (
                        "persists",
                        t(
                            "Syntes fortfarande på slutprovet",
                            "ما زال ظاهرًا في التقييم النهائي",
                        ),
                    )
                } else {
                    (
                        "not-seen-in-final",
                        t("Syntes inte på slutprovet", "لم يظهر في التقييم النهائي"),
                    )
                };
                Value::object([
                    ("misconception", m.value()),
                    ("initial", Value::from(s.initial)),
                    ("practice", Value::from(s.practice)),
                    ("final", Value::from(s.final_count)),
                    ("status", Value::from(status)),
                    ("label", label.value()),
                ])
            })
            .collect();

        let next_step = if not_mastered.is_empty() {
            topic::next_topic()
        } else {
            let list = |lang: fn(&Text) -> &str, items: &[Text]| {
                items.iter().map(lang).collect::<Vec<_>>().join(", ")
            };
            let titles: Vec<Text> = not_mastered.iter().map(|o| o.title()).collect();
            let names: Vec<Text> = persisting.iter().map(|m| m.name()).collect();
            let mut sv = format!(
                "Repetera lektionen och öva mer på: {}.",
                list(|x| &x.sv, &titles)
            );
            let mut ar = format!("راجع الدرس وتدرّب أكثر على: {}.", list(|x| &x.ar, &titles));
            if !names.is_empty() {
                sv.push_str(&format!(
                    " Fokusera särskilt på: {}.",
                    list(|x| &x.sv, &names)
                ));
                ar.push_str(&format!(" ركّز خصوصًا على: {}.", list(|x| &x.ar, &names)));
            }
            t(sv, ar)
        };

        let practice: Vec<&Response> = self
            .responses
            .iter()
            .filter(|r| r.phase == Phase::Practice)
            .collect();
        Ok(Value::object([
            ("student", Value::from(self.student.as_str())),
            ("grade", Value::from(self.grade)),
            ("topic", topic::title().value()),
            ("curriculum", topic::curriculum()),
            ("overall", status_value(overall)),
            ("metrics", self.assessment_metrics()),
            ("initial", self.assessment_score(Phase::Initial)),
            ("final", self.assessment_score(Phase::Final)),
            (
                "practice",
                Value::object([
                    ("items", Value::from(practice.len())),
                    (
                        "first_try_correct",
                        Value::from(practice.iter().filter(|r| r.correct && r.attempts == 1).count()),
                    ),
                    ("capped", Value::from(self.capped)),
                ]),
            ),
            ("objectives", Value::List(rows)),
            (
                "strengths",
                Value::List(mastered.iter().map(|o| o.title().value()).collect()),
            ),
            (
                "weaknesses",
                Value::List(not_mastered.iter().map(|o| o.title().value()).collect()),
            ),
            ("misconceptions", Value::List(misconceptions)),
            ("next_step", next_step.value()),
            ("rule", mastery_rule().value()),
            ("mastery_results", Value::List(mastery_results)),
            (
                "generated_by",
                t(
                    "Beräknat av MÄTARA:s regelbaserade matematikmotor utifrån dina svar. Ingen AI-modell används.",
                    "حُسبت النتيجة بواسطة محرك الرياضيات القائم على القواعد في MÄTARA استنادًا إلى إجاباتك. لا يُستخدم أي نموذج ذكاء اصطناعي.",
                )
                .value(),
            ),
        ]))
    }

    /// The mastery decision for one objective. It rests on the final
    /// assessment; practice successes are kept as supporting evidence.
    fn mastery(&self, objective: Objective) -> MasteryResult {
        let finals: Vec<&Response> = self
            .responses
            .iter()
            .filter(|r| r.phase == Phase::Final && r.item.objective == objective)
            .collect();
        let correct = finals.iter().filter(|r| r.correct).count();
        let status = mastery_status(correct, finals.len());

        let evidence = self
            .responses
            .iter()
            .filter(|r| r.item.objective == objective)
            .filter(|r| r.phase == Phase::Final || (r.phase == Phase::Practice && r.correct))
            .map(|r| r.assessment.submission().clone())
            .collect();
        let mut result = MasteryResult::new(objective.reference(), status, evidence)
            .expect("final assessment evidence is always recorded");

        let gaps: BTreeSet<Misconception> = finals
            .iter()
            .flat_map(|r| r.misconceptions.iter().copied())
            .collect();
        for gap in &gaps {
            result = result.with_gap(gap.name().sv).expect("names are non-empty");
        }
        if status != MasteryStatus::Mastered {
            if gaps.is_empty() {
                result = result
                    .with_gap("Alla uppgifter för målet på slutprovet var inte rätt.")
                    .expect("non-empty");
            }
            result = result
                .with_next_action(format!("Öva mer på: {}", objective.title().sv))
                .expect("non-empty");
        }
        result
    }

    fn objective_row(&self, objective: Objective, result: &MasteryResult) -> Value {
        let (ic, it) = self.score(Phase::Initial, objective);
        let (fc, ft) = self.score(Phase::Final, objective);
        let practice: Vec<&Response> = self
            .responses
            .iter()
            .filter(|r| r.phase == Phase::Practice && r.item.objective == objective)
            .collect();
        let pf = practice
            .iter()
            .filter(|r| r.correct && r.attempts == 1)
            .count();
        let because = match result.status() {
            MasteryStatus::Mastered => t(
                "Alla uppgifter för målet på slutprovet var rätt.",
                "كانت جميع أسئلة هذا الهدف في التقييم النهائي صحيحة.",
            ),
            MasteryStatus::Developing => t(
                "En del av uppgifterna för målet på slutprovet var rätt. Det räcker inte för att visa att målet behärskas.",
                "بعض أسئلة هذا الهدف في التقييم النهائي كانت صحيحة، وهذا لا يكفي لإثبات إتقانه.",
            ),
            MasteryStatus::NotMastered => t(
                "Ingen av uppgifterna för målet på slutprovet var rätt.",
                "لم يكن أي من أسئلة هذا الهدف في التقييم النهائي صحيحًا.",
            ),
            MasteryStatus::InsufficientEvidence => t(
                "Det finns för få svar för att bedöma målet.",
                "لا توجد إجابات كافية للحكم على هذا الهدف.",
            ),
        };
        let reasoning = t(
            format!(
                "Slutprov: {fc} av {ft} rätt. Kartläggning: {ic} av {it} rätt. Övning: {pf} av {} rätt på första försöket. {}",
                practice.len(),
                because.sv
            ),
            format!(
                "التقييم النهائي: {fc} من {ft} صحيحة. التقييم الأولي: {ic} من {it}. التدريب: {pf} من {} صحيحة من المحاولة الأولى. {}",
                practice.len(),
                because.ar
            ),
        );
        let evidence: Vec<Value> = self
            .responses
            .iter()
            .filter(|r| r.item.objective == objective && r.phase != Phase::Practice)
            .map(|r| {
                Value::object([
                    ("phase", Value::from(r.phase.id())),
                    ("phase_label", r.phase.label().value()),
                    ("item", Value::from(r.item.id.as_str())),
                    ("prompt", r.item.prompt.value()),
                    ("math", r.item.math.clone().into()),
                    ("answer", r.answer.value()),
                    ("expected", r.item.answer.value()),
                    ("correct", Value::from(r.correct)),
                    (
                        "misconceptions",
                        Value::List(r.misconceptions.iter().map(|m| m.name().value()).collect()),
                    ),
                    ("assessment", Value::from(&r.assessment)),
                ])
            })
            .collect();
        // Exactly one mastery status per objective: the engine's
        // MasteryResult. The initial assessment is reported as a score only.
        Value::object([
            ("objective", objective.value()),
            ("status", status_value(result.status())),
            (
                "initial",
                Value::object([("correct", Value::from(ic)), ("total", Value::from(it))]),
            ),
            (
                "final",
                Value::object([("correct", Value::from(fc)), ("total", Value::from(ft))]),
            ),
            (
                "practice",
                Value::object([
                    ("first_try_correct", Value::from(pf)),
                    ("total", Value::from(practice.len())),
                ]),
            ),
            ("reasoning", reasoning.value()),
            ("evidence", Value::List(evidence)),
            ("result", Value::from(result)),
        ])
    }
}

/// Mastery requires every final-assessment item for the objective to be
/// correct, and at least two such items: one correct answer is never enough.
pub fn mastery_status(correct: usize, total: usize) -> MasteryStatus {
    if total < 2 {
        MasteryStatus::InsufficientEvidence
    } else if correct == total {
        MasteryStatus::Mastered
    } else if correct * 2 >= total {
        MasteryStatus::Developing
    } else {
        MasteryStatus::NotMastered
    }
}

fn mastery_rule() -> Text {
    t(
        "Så bedöms behärskning: ett mål behärskas när alla slutprovsuppgifter för målet är rätt (minst två uppgifter per mål). Hälften rätt räknas som \"delvis\". Kartläggningen visar utgångsläget, och övningen räknas som stödjande underlag men avgör inte ensam.",
        "طريقة الحكم على الإتقان: يُعدّ الهدف متقَنًا عندما تكون جميع أسئلته في التقييم النهائي صحيحة (سؤالان على الأقل لكل هدف). الإجابة الصحيحة عن النصف تُعدّ \"جزئية\". يُظهر التقييم الأولي نقطة البداية، ويُعدّ التدريب دليلًا داعمًا لكنه لا يحسم النتيجة وحده.",
    )
}

pub(crate) fn status_value(status: MasteryStatus) -> Value {
    let label = match status {
        MasteryStatus::Mastered => t("Behärskas", "متقَن"),
        MasteryStatus::Developing => t("Delvis", "متقَن جزئيًا"),
        MasteryStatus::NotMastered => t("Inte ännu", "غير متقَن بعد"),
        MasteryStatus::InsufficientEvidence => t("För lite underlag", "أدلة غير كافية"),
    };
    Value::object([
        ("id", Value::from(status.as_str())),
        ("label", label.value()),
    ])
}
