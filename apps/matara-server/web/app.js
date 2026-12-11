'use strict';

// MÄTARA student interface. All educational content and decisions come from
// the server (the Mathematics Engine via the learning coordinator); this file
// only renders them and sends the student's answers back.

const UI = {
  sv: {
    tagline: 'Lärande och mätning av behärskning',
    entryTitle: 'Börja lära dig',
    entryLead: 'Fyll i dina uppgifter. En exempelprofil är redan ifylld så att du kan testa direkt.',
    name: 'Namn eller smeknamn', grade: 'Årskurs', subject: 'Ämne', topic: 'Område',
    start: 'Börja lära dig', gradeN: 'Årskurs {n}', resume: 'Fortsätt där du var',
    curriculum: 'Koppling till kursplanen', objectives: 'Lärandemål (MÄTARA:s tolkning)',
    officialExcerpt: 'Utdrag ur kursplanen', interpretation: 'MÄTARA:s tolkning',
    framework: 'Läroplan', cSubject: 'Ämne', stage: 'Stadium', area: 'Område',
    viewDashboard: 'Visa min översikt',
    submit: 'Svara', next: 'Nästa', attempt: 'Försök {a} av {m}',
    questionN: 'Fråga {n} av {total}', goalsDone: 'Mål klara i övningen: {done} av {total} · {items} uppgifter',
    hint: 'Ledtråd', why: 'Varför blev det fel?', misconception: 'Trolig missuppfattning',
    solution: 'Förklaring', answer: 'Rätt svar', tryAgain: 'Försök igen. Du har {n} försök kvar.',
    numerator: 'Täljare', denominator: 'Nämnare', yourAnswer: 'Ditt svar', recorded: 'Svaret är sparat',
    chooseOne: 'Välj ett alternativ.', selectAll: 'Markera minst ett alternativ.', fillIn: 'Fyll i svaret.',
    multiHelp: 'Markera alla som stämmer.',
    focus: 'Fokus för dig', review: 'Repetition', commonMistakes: 'Missuppfattningar från din kartläggning',
    factor: 'Dela varje del i {k}',
    reportTitle: 'Din behärskningsrapport', overall: 'Samlad bedömning',
    initialA: 'Kartläggning', finalA: 'Slutprov', practiceT: 'Övning',
    practiceLine: '{items} övningsuppgifter, {first} rätt på första försöket',
    before: 'Före', after: 'Efter', evidence: 'Visa underlag', correctMark: 'rätt', wrongMark: 'fel',
    expected: 'Förväntat svar', misconceptionsT: 'Missuppfattningar', noneMis: 'Inga missuppfattningar identifierades.',
    strengths: 'Styrkor', weaknesses: 'Att arbeta vidare med', nothing: 'Inget här ännu.',
    nextStep: 'Rekommenderat nästa steg', rule: 'Så räknas resultatet',
    seenIn: 'Kartläggning: {a} · Övning: {b} · Slutprov: {c}',
    dashboard: 'Översikt', dashTitle: 'Översikt för {name}', status: 'Nuvarande status',
    inProgress: 'Pågår', continue: 'Fortsätt', repeat: 'Gör om', newSession: 'Nytt lärpass',
    history: 'Alla lärpass', attemptN: 'Pass {n}', noSessions: 'Inga lärpass ännu.',
    complete: 'Klart', viewReport: 'Visa rapport', loading: 'Laddar…',
    errorGeneric: 'Något gick fel.', sessionGone: 'Lärpasset finns inte längre (servern har startats om). Börja ett nytt.',
    footer: 'Prototyp. Innehållet skapas lokalt av en regelbaserad matematikmotor. Ingen AI-modell används.',
    beforeAfter: 'Före och efter lektionen', objectiveCol: 'Lärandemål', statusCol: 'Status',
    subject_mathematics: 'Matematik',
    answeredOf: 'besvarade {a} av {t}', correctOf: 'rätt {c} av {t}',
    correctPending: 'antal rätt visas när delen är klar', notStarted: 'inte påbörjad',
    initialCorrect: 'Kartläggning, rätt svar', finalCorrect: 'Slutprov, rätt svar',
    masteryStatus: 'Behärskning', startedAt: 'startat {time}',
    resultsFrom: 'Resultat från pass {n}', resultsNote: 'Det här är det senaste avslutade passet. Pass {m} pågår fortfarande.',
    inProgressPhase: 'Pågår: {phase}', startAnother: 'Starta ett nytt pass',
    newSessionNote: 'Ett nytt pass börjar om från början. Det pågående passet finns kvar och kan fortsättas senare.',
    entryActive: 'Du har ett pågående pass. Fortsätt där du var, eller starta ett nytt pass.',
    repeatNew: 'Gör om (nytt pass)', initialCol: 'Kartläggning, rätt', finalCol: 'Slutprov, rätt', sessionCol: 'Pass',
  },
  ar: {
    tagline: 'التعلّم وقياس الإتقان',
    entryTitle: 'ابدأ التعلّم',
    entryLead: 'أدخل بياناتك. الملف التجريبي معبّأ مسبقًا لتجربة النظام مباشرة.',
    name: 'الاسم أو اللقب', grade: 'الصف', subject: 'المادة', topic: 'الموضوع',
    start: 'ابدأ التعلّم', gradeN: 'الصف {n}', resume: 'تابع من حيث توقفت',
    curriculum: 'الصلة بالمنهج', objectives: 'أهداف التعلّم (تفسير MÄTARA)',
    officialExcerpt: 'مقتطف من المنهج', interpretation: 'تفسير MÄTARA',
    framework: 'المنهج', cSubject: 'المادة', stage: 'المرحلة', area: 'المجال',
    viewDashboard: 'عرض لوحتي',
    submit: 'أجب', next: 'التالي', attempt: 'المحاولة {a} من {m}',
    questionN: 'السؤال {n} من {total}', goalsDone: 'الأهداف المكتملة في التدريب: {done} من {total} · {items} تمرينًا',
    hint: 'تلميح', why: 'لماذا الإجابة خاطئة؟', misconception: 'فهم خاطئ محتمل',
    solution: 'الشرح', answer: 'الإجابة الصحيحة', tryAgain: 'حاول مرة أخرى. بقيت لك {n} محاولات.',
    numerator: 'البسط', denominator: 'المقام', yourAnswer: 'إجابتك', recorded: 'تم حفظ الإجابة',
    chooseOne: 'اختر إجابة.', selectAll: 'اختر خيارًا واحدًا على الأقل.', fillIn: 'اكتب الإجابة.',
    multiHelp: 'اختر كل ما ينطبق.',
    focus: 'تركيز لك', review: 'مراجعة', commonMistakes: 'أنماط الفهم الخاطئ من تقييمك الأولي',
    factor: 'قسّم كل جزء إلى {k}',
    reportTitle: 'تقرير إتقانك', overall: 'التقييم العام',
    initialA: 'التقييم الأولي', finalA: 'التقييم النهائي', practiceT: 'التدريب',
    practiceLine: '{items} تمرينًا، {first} منها صحيحة من المحاولة الأولى',
    before: 'قبل', after: 'بعد', evidence: 'عرض الأدلة', correctMark: 'صحيحة', wrongMark: 'خاطئة',
    expected: 'الإجابة المتوقعة', misconceptionsT: 'أنماط الفهم الخاطئ', noneMis: 'لم يُرصد أي فهم خاطئ.',
    strengths: 'نقاط القوة', weaknesses: 'ما يحتاج إلى مزيد من العمل', nothing: 'لا شيء هنا بعد.',
    nextStep: 'الخطوة التالية المقترحة', rule: 'كيف تُحسب النتيجة',
    seenIn: 'التقييم الأولي: {a} · التدريب: {b} · التقييم النهائي: {c}',
    dashboard: 'اللوحة', dashTitle: 'لوحة {name}', status: 'الحالة الحالية',
    inProgress: 'قيد التقدّم', continue: 'تابع', repeat: 'أعد التجربة', newSession: 'جلسة جديدة',
    history: 'كل الجلسات', attemptN: 'الجلسة {n}', noSessions: 'لا توجد جلسات تعلّم بعد.',
    complete: 'مكتملة', viewReport: 'عرض التقرير', loading: 'جارٍ التحميل…',
    errorGeneric: 'حدث خطأ ما.', sessionGone: 'لم تعد الجلسة موجودة (أُعيد تشغيل الخادم). ابدأ جلسة جديدة.',
    footer: 'نموذج أولي. يُنشأ المحتوى محليًا بواسطة محرك رياضيات قائم على القواعد. لا يُستخدم أي نموذج ذكاء اصطناعي.',
    beforeAfter: 'قبل الدرس وبعده', objectiveCol: 'هدف التعلّم', statusCol: 'الحالة',
    subject_mathematics: 'الرياضيات',
    answeredOf: 'أُجيب عن {a} من {t}', correctOf: 'صحيحة {c} من {t}',
    correctPending: 'يظهر عدد الإجابات الصحيحة عند انتهاء هذا الجزء', notStarted: 'لم يبدأ بعد',
    initialCorrect: 'التقييم الأولي، الإجابات الصحيحة', finalCorrect: 'التقييم النهائي، الإجابات الصحيحة',
    masteryStatus: 'الإتقان', startedAt: 'بدأت {time}',
    resultsFrom: 'نتائج الجلسة {n}', resultsNote: 'هذه آخر جلسة مكتملة. الجلسة {m} ما زالت قيد التقدّم.',
    inProgressPhase: 'قيد التقدّم: {phase}', startAnother: 'ابدأ جلسة جديدة',
    newSessionNote: 'تبدأ الجلسة الجديدة من البداية. تبقى الجلسة الحالية محفوظة ويمكن متابعتها لاحقًا.',
    entryActive: 'لديك جلسة قيد التقدّم. تابع من حيث توقفت، أو ابدأ جلسة جديدة.',
    repeatNew: 'أعد التجربة (جلسة جديدة)', initialCol: 'التقييم الأولي، صحيحة', finalCol: 'التقييم النهائي، صحيحة', sessionCol: 'الجلسة',
  },
};

const store = {
  get(key) { try { return localStorage.getItem(key); } catch { return null; } },
  set(key, value) {
    try {
      if (value == null) localStorage.removeItem(key); else localStorage.setItem(key, value);
    } catch { /* storage unavailable: the app still works without it */ }
  },
};

const state = {
  lang: store.get('matara.lang') === 'ar' ? 'ar' : 'sv',
  session: store.get('matara.session'),
  student: store.get('matara.student'),
  catalog: null,
  view: { type: 'loading' },
  busy: false,
};

const $ = (sel, root = document) => root.querySelector(sel);
const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
const enc = encodeURIComponent;

function ui(key, vars) {
  let text = UI[state.lang][key] || UI.sv[key] || key;
  if (vars) for (const [k, v] of Object.entries(vars)) text = text.split('{' + k + '}').join(String(v));
  return text;
}

function tr(text) {
  if (text == null) return '';
  if (typeof text === 'string') return text;
  return text[state.lang] || text.sv || '';
}

function esc(value) {
  return String(value).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

// Escapes text and typesets fractions such as 3/4 or ?/12.
function rich(value) {
  return esc(value).replace(/(\d+|\?)\/(\d+|\?)/g, '<span class="frac"><span>$1</span><span>$2</span></span>');
}

async function api(method, path, data) {
  const options = { method, headers: {} };
  if (data) {
    options.body = new URLSearchParams(data).toString();
    options.headers['Content-Type'] = 'application/x-www-form-urlencoded';
  }
  const response = await fetch(path, options);
  let body = null;
  try { body = await response.json(); } catch { /* non-JSON error page */ }
  if (!response.ok) {
    const error = new Error((body && body.error) || response.statusText);
    error.status = response.status;
    throw error;
  }
  return body;
}

let toastTimer = null;
function toast(message, kind = '') {
  const el = $('#toast');
  el.textContent = message;
  el.className = kind;
  el.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { el.hidden = true; }, kind === 'error' ? 5000 : 1600);
}

function fail(error) {
  console.error(error);
  toast(error && error.message ? error.message : ui('errorGeneric'), 'error');
}

async function busy(task) {
  if (state.busy) return;
  state.busy = true;
  try { await task(); } catch (error) { fail(error); } finally { state.busy = false; }
}

// ---------------------------------------------------------------- navigation

function setView(view, keepScroll) {
  state.view = view;
  render();
  if (!keepScroll) window.scrollTo({ top: 0 });
}

function setSession(id) {
  state.session = id;
  store.set('matara.session', id);
}

function rememberStudent(name) {
  state.student = name;
  store.set('matara.student', name);
}

async function goEntry() {
  if (!state.catalog) state.catalog = await api('GET', '/api/catalog');
  setView({ type: 'entry' });
}

async function resume() {
  if (!state.session) return goEntry();
  try {
    showPayload(await api('GET', `/api/sessions/${enc(state.session)}`));
  } catch (error) {
    if (error.status === 404) {
      setSession(null);
      toast(ui('sessionGone'));
      return goEntry();
    }
    throw error;
  }
}

async function showPayload(payload, keepScroll) {
  if (payload.session) {
    setSession(payload.session.id);
    rememberStudent(payload.session.student);
    state.meta = payload.session;
  }
  if (payload.screen.kind === 'complete') return showReport(payload.session.id);
  setView({ type: 'screen', screen: payload.screen, feedback: payload.screen.feedback || null }, keepScroll);
}

async function showReport(id) {
  const report = await api('GET', `/api/sessions/${enc(id)}/report`);
  setView({ type: 'report', report, meta: state.meta });
}

async function showDashboard(name) {
  const data = await api('GET', `/api/dashboard?student=${enc(name)}`);
  setView({ type: 'dashboard', data });
}

async function startSession(form) {
  showPayload(await api('POST', '/api/sessions', form));
}

function repeatSession(meta) {
  return startSession({ student: meta.student, grade: meta.grade, subject: meta.engine, topic: meta.topic });
}

async function advance() {
  showPayload(await api('POST', `/api/sessions/${enc(state.session)}/advance`));
}

async function submitAnswer(item, answer) {
  const previous = state.view.screen;
  const payload = await api('POST', `/api/sessions/${enc(state.session)}/respond`, { item: item.id, answer });
  const feedback = payload.screen.feedback || {};
  if (feedback.invalid) {
    $('.fb-inline').textContent = tr(feedback.message);
  } else if (feedback.recorded) {
    toast(ui('recorded'), 'ok');
    showPayload(payload);
  } else if (feedback.retry) {
    showPayload(payload, true);
  } else {
    setView({ type: 'answered', screen: previous, feedback, next: payload }, true);
  }
}

// ------------------------------------------------------------------ actions

const actions = {
  advance: () => busy(advance),
  next: () => busy(() => showPayload(state.view.next)),
  dashboard: () => busy(() => showDashboard(state.student)),
  entry: () => busy(goEntry),
  repeat: (el) => busy(() => {
    const meta = el.dataset.index != null ? state.view.data.sessions[Number(el.dataset.index)].session : state.view.meta || state.meta;
    return repeatSession(meta);
  }),
  continue: (el) => busy(() => { setSession(el.dataset.session); return resume(); }),
  report: (el) => busy(() => {
    state.meta = state.view.data.sessions[Number(el.dataset.index)].session;
    return showReport(el.dataset.session);
  }),
  resume: () => busy(resume),
};

// ---------------------------------------------------------------- rendering

function render() {
  const root = document.documentElement;
  root.lang = state.lang;
  root.dir = state.lang === 'ar' ? 'rtl' : 'ltr';
  $$('.lang button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.lang === state.lang)));
  $('.tagline').textContent = ui('tagline');
  $('#foot').textContent = ui('footer');
  const dash = $('#nav-dashboard');
  dash.hidden = !state.student || state.view.type === 'dashboard';
  dash.textContent = ui('dashboard');
  const fresh = $('#nav-new');
  fresh.hidden = state.view.type === 'entry' || state.view.type === 'loading';
  fresh.textContent = ui('newSession');

  const app = $('#app');
  const view = state.view;
  if (view.type === 'loading') app.innerHTML = `<p class="muted center">${esc(ui('loading'))}</p>`;
  else if (view.type === 'entry') renderEntry(app);
  else if (view.type === 'screen') renderScreen(app, view);
  else if (view.type === 'answered') renderAnswered(app, view);
  else if (view.type === 'report') renderReport(app, view.report);
  else if (view.type === 'dashboard') renderDashboard(app, view.data);
  wireScalers(app);
}

function chip(status, extraClass = '') {
  if (!status) return '';
  return `<span class="chip ${esc(status.id || '')} ${extraClass}">${esc(tr(status.label))}</span>`;
}

function barHtml(bar, extra = '') {
  let cells = '';
  for (let i = 0; i < bar.parts; i += 1) cells += `<span class="cell${i < bar.shaded ? ' on' : ''}"></span>`;
  return `<div class="bar ${extra}" role="img" aria-label="${esc(`${bar.shaded} / ${bar.parts}`)}">${cells}</div>`;
}

function blockHtml(block) {
  switch (block.type) {
    case 'text':
      return `<p>${rich(tr(block.text))}</p>`;
    case 'bars':
      return `<figure><div class="bars">${block.bars.map((b) => barHtml(b)).join('')}</div><figcaption>${rich(tr(block.caption))}</figcaption></figure>`;
    case 'steps':
      return `<div class="steps"><h4>${rich(tr(block.title))}</h4><ol>${block.steps.map((s) => `<li>${rich(s)}</li>`).join('')}</ol></div>`;
    case 'scaler':
      return `<div class="scaler" data-n="${block.numerator}" data-d="${block.denominator}">
        <div class="bars scaler-bar"></div>
        <div class="eq"></div>
        <label><span class="scaler-label"></span><br><input type="range" min="1" max="${block.max}" value="1"></label>
        <p class="small">${rich(tr(block.caption))}</p></div>`;
    case 'bar':
      return `<div class="bars">${barHtml(block)}</div>`;
    default:
      return '';
  }
}

// Interactive lesson model: purely a visualisation of a/b = (a·k)/(b·k).
function wireScalers(root) {
  $$('.scaler', root).forEach((el) => {
    const n = Number(el.dataset.n);
    const d = Number(el.dataset.d);
    const input = $('input', el);
    const update = () => {
      const k = Number(input.value);
      $('.scaler-bar', el).innerHTML = barHtml({ parts: d, shaded: n }) + barHtml({ parts: d * k, shaded: n * k });
      $('.eq', el).innerHTML = k === 1
        ? rich(`${n}/${d}`)
        : `${rich(`${n}/${d}`)} = ${rich(`${n * k}/${d * k}`)}`;
      $('.scaler-label', el).textContent = ui('factor', { k });
    };
    input.addEventListener('input', update);
    update();
  });
}

function journeyHtml(screen) {
  const steps = (screen.journey || []).map((j) => `<li class="step ${esc(j.state)}"><span class="dot"></span><span>${esc(tr(j.label))}</span></li>`).join('');
  const p = screen.progress || { done: 0, total: 1 };
  let label = '';
  let pct = p.total ? (100 * p.done) / p.total : 0;
  if (screen.phase === 'initial' || screen.phase === 'final') {
    if (screen.kind === 'question') label = ui('questionN', { n: p.done + 1, total: p.total });
    else label = `${tr(screen.phase_label)}: ${ui('answeredOf', { a: p.done, t: p.total })}`;
  } else if (screen.phase === 'practice') {
    label = ui('goalsDone', { done: p.done, total: p.total, items: p.practice_items });
  } else {
    label = tr(screen.phase_label);
    pct = screen.phase === 'lesson' ? 0 : pct;
  }
  return `<div class="card"><nav class="journey" aria-label="${esc(tr(screen.phase_label))}"><ol>${steps}</ol></nav>
    <div class="progress" role="progressbar" aria-valuenow="${Math.round(pct)}" aria-valuemin="0" aria-valuemax="100"><div class="progress-fill" style="width:${pct}%"></div></div>
    <p class="progress-label">${esc(label)}</p></div>`;
}

function actionButton(screen) {
  return screen.action ? `<div class="actions"><button class="primary" type="button" data-action="advance">${esc(tr(screen.action))}</button></div>` : '';
}

function misconceptionCard(m) {
  return `<div class="mis-card"><strong>${esc(tr(m.name))}</strong><p>${rich(tr(m.explanation))}</p></div>`;
}

function curriculumHtml(c) {
  if (!c) return '';
  const source = c.source;
  const requirement = c.requirement;
  const citation = requirement && source && source.url.startsWith('https://')
    ? `<div id="curriculum-requirement">
        <h4>${esc(ui('officialExcerpt'))}</h4>
        <blockquote lang="${esc(source.language)}" dir="ltr">${esc(requirement.excerpt)}</blockquote>
        <p class="small"><a href="${esc(source.url)}">${esc(source.authority)} · ${esc(source.edition)}</a>
        <bdi lang="${esc(source.language)}">${esc(requirement.ref.locator)}</bdi></p>
      </div>` : '';
  return `<div class="curriculum"><h3>${esc(ui('curriculum'))}</h3><dl>
    <dt>${esc(ui('framework'))}</dt><dd>${esc(c.framework)}</dd>
    <dt>${esc(ui('cSubject'))}</dt><dd>${esc(c.subject)}</dd>
    <dt>${esc(ui('stage'))}</dt><dd>${esc(c.stage)}</dd>
    <dt>${esc(ui('area'))}</dt><dd>${esc(c.area)}</dd></dl>
    ${citation}<p class="note">${esc(tr(c.note))}</p></div>`;
}

function curriculumMappingHtml(mapping, curriculum) {
  const reference = mapping?.requirement;
  const passage = curriculum?.requirement?.ref;
  if (!reference || !passage || reference.source_id !== passage.source_id
      || reference.revision !== passage.revision || reference.locator !== passage.locator) return '';
  return `<p class="small">${esc(ui('interpretation'))} · ${esc(tr(mapping.interpretation))}
    <a href="#curriculum-requirement">${esc(ui('officialExcerpt'))}</a></p>`;
}

function objectivesHtml(objectives, curriculum) {
  if (!objectives || !objectives.length) return '';
  return `<h3>${esc(ui('objectives'))}</h3><ol class="objective-list">${objectives.map((o) => `<li>${esc(tr(o.title))}
    ${curriculumMappingHtml(o.curriculum_mapping, curriculum)}</li>`).join('')}</ol>`;
}

function renderEntry(app) {
  const subjects = (state.catalog && state.catalog.subjects) || [];
  const name = state.student || 'Sara';
  const active = Boolean(state.session && state.meta && !state.meta.complete);
  app.innerHTML = `<div class="entry">
    <section class="card">
      <h1 class="hero-title">${esc(ui('entryTitle'))}</h1>
      <p class="muted">${esc(ui('entryLead'))}</p>
      <form id="entry-form" class="form-grid" novalidate>
        <label class="field wide">${esc(ui('name'))}<input name="student" maxlength="40" required value="${esc(name)}" autocomplete="nickname"></label>
        <label class="field">${esc(ui('grade'))}<select name="grade">${[1, 2, 3, 4, 5, 6, 7, 8, 9].map((g) => `<option value="${g}" ${g === 6 ? 'selected' : ''}>${esc(ui('gradeN', { n: g }))}</option>`).join('')}</select></label>
        <label class="field">${esc(ui('subject'))}<select name="subject">${subjects.map((s) => `<option value="${esc(s.id)}">${esc(UI[state.lang]['subject_' + s.id] || s.name)}</option>`).join('')}</select></label>
        <label class="field wide">${esc(ui('topic'))}<select name="topic"></select></label>
        ${active ? `<p class="wide note">${esc(ui('entryActive'))}</p>` : ''}
        <div class="actions wide">
          ${active ? `<button class="primary" type="button" data-action="resume">${esc(ui('resume'))}</button>` : ''}
          <button class="${active ? 'secondary' : 'primary'}" type="submit">${esc(ui(active ? 'startAnother' : 'start'))}</button>
          ${state.student ? `<button class="ghost" type="button" data-action="dashboard">${esc(ui('viewDashboard'))}</button>` : ''}
        </div>
      </form>
    </section>
    <aside class="card" id="topic-info"></aside>
  </div>`;

  const form = $('#entry-form');
  const updateTopics = () => {
    const subject = subjects.find((s) => s.id === form.subject.value);
    const topics = subject ? subject.topics : [];
    form.topic.innerHTML = topics.map((t) => `<option value="${esc(t.id)}">${esc(tr(t.title))} (${esc(ui('gradeN', { n: t.grade }))})</option>`).join('');
    updateInfo();
  };
  const updateInfo = () => {
    const subject = subjects.find((s) => s.id === form.subject.value);
    const topic = subject && subject.topics.find((t) => t.id === form.topic.value);
    $('#topic-info').innerHTML = topic ? `<h2>${esc(tr(topic.title))}</h2>${curriculumHtml(topic.curriculum)}${objectivesHtml(topic.objectives, topic.curriculum)}` : '';
  };
  form.subject.addEventListener('change', updateTopics);
  form.topic.addEventListener('change', updateInfo);
  updateTopics();
  form.addEventListener('submit', (event) => {
    event.preventDefault();
    const data = Object.fromEntries(new FormData(form));
    if (!data.student.trim()) { form.student.focus(); return; }
    busy(() => startSession(data));
  });
}

function renderScreen(app, view) {
  const screen = view.screen;
  let body = '';
  if (screen.kind === 'question') body = questionHtml(screen.item, view.feedback, false);
  else if (screen.kind === 'info') body = infoHtml(screen);
  else if (screen.kind === 'summary') body = summaryHtml(screen);
  else if (screen.kind === 'lesson') body = lessonHtml(screen);
  else if (screen.kind === 'explanation') body = explanationHtml(screen);
  app.innerHTML = journeyHtml(screen) + `<section class="card">${body}</section>`;
  if (screen.kind === 'question') wireQuestion(screen.item);
}

function renderAnswered(app, view) {
  app.innerHTML = journeyHtml(view.screen) + `<section class="card">${questionHtml(view.screen.item, null, true)}
    ${feedbackHtml(view.feedback)}
    <div class="actions"><button class="primary" type="button" data-action="next" id="next">${esc(ui('next'))}</button></div></section>`;
  const next = $('#next');
  if (next) next.focus();
}

function infoHtml(screen) {
  return `<h1>${esc(tr(screen.title))}</h1>${(screen.blocks || []).map(blockHtml).join('')}
    ${objectivesHtml(screen.objectives, screen.curriculum)}${curriculumHtml(screen.curriculum)}${actionButton(screen)}`;
}

function summaryHtml(screen) {
  const rows = screen.results.map((r) => `<li><span>${esc(tr(r.objective.title))}</span>
    <span><span class="score">${r.correct}/${r.total}</span> <span class="chip ${esc(r.status)}">${esc(tr(r.label))}</span></span></li>`).join('');
  const mis = screen.misconceptions.length
    ? `<h3>${esc(ui('misconceptionsT'))}</h3>${screen.misconceptions.map(misconceptionCard).join('')}`
    : `<p class="muted">${esc(ui('noneMis'))}</p>`;
  return `<h1>${esc(tr(screen.title))}</h1><ul class="results">${rows}</ul>${mis}<p>${esc(tr(screen.text))}</p>${actionButton(screen)}`;
}

function lessonHtml(screen) {
  const lesson = screen.lesson;
  const sections = lesson.sections.map((s) => `<details class="lesson-sec ${s.focus ? 'focus' : ''}" ${s.focus ? 'open' : ''}>
      <summary><span>${esc(tr(s.title))}</span><span class="chip ${s.focus ? '' : 'secure'}">${esc(ui(s.focus ? 'focus' : 'review'))}</span></summary>
      <div class="content">${s.blocks.map(blockHtml).join('')}
        ${curriculumMappingHtml(s.curriculum_mapping, lesson.curriculum)}</div></details>`).join('');
  const mis = lesson.misconceptions.length
    ? `<h3>${esc(ui('commonMistakes'))}</h3>${lesson.misconceptions.map(misconceptionCard).join('')}`
    : '';
  return `<h1>${esc(tr(screen.topic))}</h1><p>${esc(tr(lesson.intro))}</p>${sections}${mis}${curriculumHtml(lesson.curriculum)}${actionButton(screen)}`;
}

function explanationHtml(screen) {
  return `<h1>${esc(tr(screen.misconception.name))}</h1><p class="muted">${esc(tr(screen.text))}</p>
    ${misconceptionCard(screen.misconception)}${actionButton(screen)}`;
}

function questionHtml(item, feedback, disabled) {
  const practice = item.max_attempts > 1;
  const dis = disabled ? 'disabled' : '';
  let input = '';
  if (item.format === 'choice' || item.format === 'multi') {
    const withBars = item.options.some((o) => o.bar);
    const kind = item.format === 'choice' ? 'radio' : 'check';
    input = `${item.format === 'multi' ? `<p class="muted">${esc(ui('multiHelp'))}</p>` : ''}
      <div class="options ${withBars ? 'grid' : ''}" role="group">${item.options.map((o) => `
        <button type="button" class="option ${kind} ${o.bar ? 'with-bar' : ''}" data-id="${esc(o.id)}" aria-pressed="false" ${dis}>
          ${o.bar ? barHtml(o.bar, 'small') : ''}<span class="opt-row"><span class="box" aria-hidden="true"></span> <span>${rich(tr(o.label))}</span></span>
        </button>`).join('')}</div>`;
  } else if (item.format === 'fraction') {
    input = `<div class="answer-row"><div class="frac-input">
      <input id="ans-num" inputmode="numeric" autocomplete="off" aria-label="${esc(ui('numerator'))}" ${dis}>
      <span class="frac-line" aria-hidden="true"></span>
      <input id="ans-den" inputmode="numeric" autocomplete="off" aria-label="${esc(ui('denominator'))}" ${dis}>
      </div></div>`;
  } else {
    input = `<div class="answer-row"><div class="num-input"><input id="ans-num" inputmode="numeric" autocomplete="off" aria-label="${esc(ui('yourAnswer'))}" ${dis}></div></div>`;
  }
  return `<div class="q-head"><span class="chip">${esc(tr(item.objective.title))}</span>
      ${practice ? `<span class="muted">${esc(ui('attempt', { a: item.attempt, m: item.max_attempts }))}</span>` : ''}</div>
    <h2 class="prompt">${rich(tr(item.prompt))}</h2>
    ${item.math ? `<div class="math">${rich(item.math)}</div>` : ''}
    ${item.bars.length ? `<div class="bars">${item.bars.map((b) => barHtml(b)).join('')}</div>` : ''}
    ${feedbackHtml(feedback)}
    <div class="answer">${input}</div>
    ${disabled ? '' : `<p class="fb-inline" role="alert"></p><div class="actions"><button class="primary" type="button" id="submit">${esc(ui('submit'))}</button></div>`}`;
}

function feedbackHtml(fb) {
  if (!fb || fb.recorded || fb.invalid) return '';
  const cls = fb.correct ? 'good' : fb.retry ? 'warn' : 'bad';
  let html = `<div class="feedback ${cls}" role="status"><strong class="title">${esc(tr(fb.message))}</strong>`;
  if (fb.why) html += `<p>${rich(tr(fb.why))}</p>`;
  if (fb.misconception) {
    html += `<div class="block"><span class="label">${esc(ui('misconception'))}</span><strong>${esc(tr(fb.misconception.name))}</strong><p>${rich(tr(fb.misconception.explanation))}</p></div>`;
  }
  if (fb.hint) html += `<div class="block"><span class="label">${esc(ui('hint'))}</span><p>${rich(tr(fb.hint))}</p></div>`;
  if (fb.retry) html += `<p class="muted">${esc(ui('tryAgain', { n: fb.attempts_left }))}</p>`;
  if (fb.answer) html += `<div class="block"><span class="label">${esc(ui('answer'))}</span><p>${rich(tr(fb.answer))}</p></div>`;
  if (fb.solution) html += `<div class="block"><span class="label">${esc(ui('solution'))}</span><p>${rich(tr(fb.solution))}</p></div>`;
  return html + '</div>';
}

function wireQuestion(item) {
  const selected = new Set();
  $$('.option').forEach((button) => button.addEventListener('click', () => {
    const id = button.dataset.id;
    if (item.format === 'choice') {
      selected.clear();
      $$('.option').forEach((b) => b.setAttribute('aria-pressed', 'false'));
    }
    if (selected.has(id)) selected.delete(id); else selected.add(id);
    button.setAttribute('aria-pressed', String(selected.has(id)));
    $('.fb-inline').textContent = '';
  }));
  const inline = (message) => { $('.fb-inline').textContent = message; };
  const submit = () => {
    let answer;
    if (item.format === 'choice' || item.format === 'multi') {
      if (!selected.size) return inline(ui(item.format === 'multi' ? 'selectAll' : 'chooseOne'));
      answer = Array.from(selected).join(',');
    } else if (item.format === 'fraction') {
      const n = $('#ans-num').value.trim();
      const d = $('#ans-den').value.trim();
      if (!n || !d) return inline(ui('fillIn'));
      answer = `${n}/${d}`;
    } else {
      answer = $('#ans-num').value.trim();
      if (!answer) return inline(ui('fillIn'));
    }
    busy(() => submitAnswer(item, answer));
  };
  $('#submit').addEventListener('click', submit);
  $$('.answer input').forEach((input) => input.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') submit();
  }));
  const first = $('.answer input');
  if (first) first.focus({ preventScroll: true });
}

function meter(label, score, cls = '') {
  const pct = score.total ? (100 * score.correct) / score.total : 0;
  return `<div class="meter ${cls}"><span>${esc(label)}</span><div class="meter-track"><div class="meter-fill" style="width:${pct}%"></div></div>
    <strong class="score">${score.correct}/${score.total}</strong></div>`;
}

function listHtml(items) {
  return items.length ? `<ul>${items.map((x) => `<li>${esc(tr(x))}</li>`).join('')}</ul>` : `<p class="muted">${esc(ui('nothing'))}</p>`;
}

function evidenceHtml(e) {
  return `<li class="${e.correct ? 'ok' : 'no'}"><span class="tag">${esc(tr(e.phase_label))}</span>
    <div>${rich(tr(e.prompt))} ${e.math ? `<strong class="score">${rich(e.math)}</strong>` : ''}</div>
    <div>${esc(ui('yourAnswer'))}: <strong>${rich(tr(e.answer))}</strong> (${esc(ui(e.correct ? 'correctMark' : 'wrongMark'))})
    ${e.correct ? '' : ` · ${esc(ui('expected'))}: ${rich(tr(e.expected))}`}</div>
    ${e.misconceptions.length ? `<div class="small">${esc(ui('misconception'))}: ${e.misconceptions.map((m) => esc(tr(m))).join(', ')}</div>` : ''}</li>`;
}

function objectiveRows(report, withEvidence) {
  return report.objectives.map((row) => `<article class="obj-row"><header><h3>${esc(tr(row.objective.title))}</h3>
      <div class="change"><span class="small">${esc(ui('masteryStatus'))}:</span> ${chip(row.status)}</div></header>
      <p>${esc(tr(row.reasoning))}</p>
      ${withEvidence ? curriculumMappingHtml(row.objective.curriculum_mapping, report.curriculum) : ''}
      ${withEvidence ? `<details><summary>${esc(ui('evidence'))}</summary><ul class="evidence">${row.evidence.map(evidenceHtml).join('')}</ul></details>` : ''}
    </article>`).join('');
}

function renderReport(app, r) {
  const mis = r.misconceptions.length
    ? r.misconceptions.map((m) => `<div class="mis-card"><strong>${esc(tr(m.misconception.name))}</strong>
        <span class="chip ${esc(m.status)}">${esc(tr(m.label))}</span>
        <p class="small">${esc(ui('seenIn', { a: m.initial, b: m.practice, c: m.final }))}</p>
        <p>${rich(tr(m.misconception.explanation))}</p></div>`).join('')
    : `<p class="muted">${esc(ui('noneMis'))}</p>`;
  app.innerHTML = `<section class="card">
      <div class="report-hero"><div>
        <h1>${esc(ui('reportTitle'))}</h1>
        <p class="muted">${esc(r.student)} · ${esc(tr(r.topic))} · ${esc(ui('gradeN', { n: r.grade }))}</p>
        <p><span class="label">${esc(ui('overall'))}</span>${chip(r.overall, 'overall')}</p>
      </div><div>
        ${meter(ui('initialCorrect'), r.initial)}
        ${meter(ui('finalCorrect'), r.final, 'final')}
        <p class="small">${esc(ui('practiceT'))}: ${esc(ui('practiceLine', { items: r.practice.items, first: r.practice.first_try_correct }))}</p>
      </div></div>
    </section>
    <section class="card"><h2>${esc(ui('beforeAfter'))}</h2>${objectiveRows(r, true)}</section>
    <section class="card cols">
      <div><h2>${esc(ui('strengths'))}</h2>${listHtml(r.strengths)}</div>
      <div><h2>${esc(ui('weaknesses'))}</h2>${listHtml(r.weaknesses)}</div>
    </section>
    <section class="card"><h2>${esc(ui('misconceptionsT'))}</h2>${mis}</section>
    <section class="card"><div class="callout"><h2>${esc(ui('nextStep'))}</h2><p>${rich(tr(r.next_step))}</p></div>
      <h3 style="margin-top:1.25rem">${esc(ui('rule'))}</h3><p class="small">${esc(tr(r.rule))}</p>
      ${curriculumHtml(r.curriculum)}
      <p class="small">${esc(tr(r.generated_by))}</p>
      <div class="actions">
        <button class="primary" type="button" data-action="dashboard">${esc(ui('dashboard'))}</button>
        <button class="secondary" type="button" data-action="repeat">${esc(ui('repeatNew'))}</button>
      </div></section>`;
}

function formatTime(seconds) {
  if (!seconds) return '';
  const locale = state.lang === 'ar' ? 'ar' : 'sv-SE';
  try {
    return new Date(seconds * 1000).toLocaleString(locale, { dateStyle: 'short', timeStyle: 'short', numberingSystem: 'latn' });
  } catch {
    return new Date(seconds * 1000).toISOString();
  }
}

// Completion and correctness are separate facts; never show one as the other.
function scoreText(label, score) {
  if (!score) return '';
  if (score.answered === 0) return `${label}: ${ui('notStarted')}`;
  const correct = score.correct == null ? ui('correctPending') : ui('correctOf', { c: score.correct, t: score.total });
  return `${label}: ${ui('answeredOf', { a: score.answered, t: score.total })} · ${correct}`;
}

function correctCell(score) {
  if (!score || score.answered === 0) return '–';
  return score.correct == null ? `<span class="small">${esc(ui('answeredOf', { a: score.answered, t: score.total }))}</span>` : `<span class="score">${score.correct}/${score.total}</span>`;
}

function sessionTitle(index, session) {
  return `${ui('attemptN', { n: index + 1 })} · ${ui('startedAt', { time: formatTime(session.started_at) })}`;
}

function renderDashboard(app, d) {
  const sessions = d.sessions;
  if (!sessions.length) {
    app.innerHTML = `<section class="card"><h1>${esc(ui('dashTitle', { name: d.student }))}</h1>
      <p>${esc(ui('noSessions'))}</p><div class="actions"><button class="primary" type="button" data-action="entry">${esc(ui('newSession'))}</button></div></section>`;
    return;
  }
  const latestIndex = sessions.length - 1;
  const latest = sessions[latestIndex];
  let doneIndex = -1;
  sessions.forEach((s, i) => { if (s.report) doneIndex = i; });
  const done = doneIndex >= 0 ? sessions[doneIndex] : null;

  // Every figure below is taken from the session it is shown with.
  const scores = latest.scores || {};
  const statusCard = latest.session.complete
    ? `<h3>${esc(sessionTitle(latestIndex, latest.session))}</h3>
       <p><span class="small">${esc(ui('overall'))}:</span> ${chip(latest.report.overall, 'overall')}</p>
       <p>${esc(scoreText(ui('initialA'), latest.report.initial))}<br>${esc(scoreText(ui('finalA'), latest.report.final))}</p>
       <div class="actions">
         <button class="primary" type="button" data-action="report" data-index="${latestIndex}" data-session="${esc(latest.session.id)}">${esc(ui('viewReport'))}</button>
         <button class="secondary" type="button" data-action="repeat" data-index="${latestIndex}">${esc(ui('repeatNew'))}</button></div>`
    : `<h3>${esc(sessionTitle(latestIndex, latest.session))}</h3>
       <p><span class="chip">${esc(ui('inProgressPhase', { phase: tr(latest.phase_label) }))}</span></p>
       <p>${esc(scoreText(ui('initialA'), scores.initial))}<br>${esc(scoreText(ui('finalA'), scores.final))}</p>
       <div class="actions">
         <button class="primary" type="button" data-action="continue" data-session="${esc(latest.session.id)}">${esc(ui('continue'))}</button>
         <button class="secondary" type="button" data-action="repeat" data-index="${latestIndex}">${esc(ui('startAnother'))}</button></div>
       <p class="note">${esc(ui('newSessionNote'))}</p>`;

  const doneHtml = done ? `<section class="card"><h2>${esc(ui('resultsFrom', { n: doneIndex + 1 }))}</h2>
      ${doneIndex !== latestIndex ? `<p class="note">${esc(ui('resultsNote', { m: latestIndex + 1 }))}</p>` : ''}
      ${meter(ui('initialCorrect'), done.report.initial)}${meter(ui('finalCorrect'), done.report.final, 'final')}
      ${objectiveRows(done.report, false)}
      <div class="cols">
        <div><h3>${esc(ui('strengths'))}</h3>${listHtml(done.report.strengths)}</div>
        <div><h3>${esc(ui('weaknesses'))}</h3>${listHtml(done.report.weaknesses)}</div>
      </div>
      <div class="callout"><h3>${esc(ui('nextStep'))}</h3><p>${rich(tr(done.report.next_step))}</p></div></section>` : '';

  const rows = sessions.map((s, i) => {
    const initial = s.report ? s.report.initial : (s.scores || {}).initial;
    const fin = s.report ? s.report.final : (s.scores || {}).final;
    return `<tr><td>${esc(ui('attemptN', { n: i + 1 }))}<br><span class="small">${esc(formatTime(s.session.started_at))}</span></td>
      <td>${s.report ? chip(s.report.overall) : `<span class="chip">${esc(ui('inProgressPhase', { phase: tr(s.phase_label) }))}</span>`}</td>
      <td>${correctCell(initial)}</td><td>${correctCell(fin)}</td>
      <td>${s.report
        ? `<button class="ghost" type="button" data-action="report" data-index="${i}" data-session="${esc(s.session.id)}">${esc(ui('viewReport'))}</button>`
        : `<button class="ghost" type="button" data-action="continue" data-session="${esc(s.session.id)}">${esc(ui('continue'))}</button>`}</td></tr>`;
  }).join('');

  app.innerHTML = `<section class="card"><h1>${esc(ui('dashTitle', { name: d.student }))}</h1>
      <h2>${esc(ui('status'))}</h2>${statusCard}</section>
    ${doneHtml}
    <section class="card"><h2>${esc(ui('history'))}</h2>
      <div style="overflow-x:auto"><table class="history"><thead><tr><th>${esc(ui('sessionCol'))}</th><th>${esc(ui('statusCol'))}</th>
        <th>${esc(ui('initialCol'))}</th><th>${esc(ui('finalCol'))}</th><th></th></tr></thead>
      <tbody>${rows}</tbody></table></div>
      <div class="actions"><button class="ghost" type="button" data-action="entry">${esc(ui('newSession'))}</button></div></section>`;
}

// --------------------------------------------------------------------- start

$$('.lang button').forEach((button) => button.addEventListener('click', () => {
  state.lang = button.dataset.lang;
  store.set('matara.lang', state.lang);
  $('#toast').hidden = true;
  render();
}));
$('#nav-dashboard').addEventListener('click', () => actions.dashboard());
$('#nav-new').addEventListener('click', () => actions.entry());
$('#app').addEventListener('click', (event) => {
  const el = event.target.closest('[data-action]');
  if (!el || el.disabled) return;
  const action = actions[el.dataset.action];
  if (action) action(el);
});

render();
busy(resume);
