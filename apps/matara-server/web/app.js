'use strict';

// MÄTARA student interface. All educational content and decisions come from
// the server (the Mathematics Engine via the learning coordinator); this file
// only renders them and sends the student's answers back.

const UI = {
  sv: {
    loadFailed: 'Det gick inte att öppna MÄTARA.', tryLoading: 'Försök igen',
    noTopics: 'Det finns inga tillgängliga områden för det här ämnet.',
    activity: 'Ditt lärpass', skip: 'Till innehållet', scores: 'Resultat', unsupported: 'Den här aktiviteten kan inte visas.',
    entryTitle: 'Börja lära dig',
    entryLead: 'Välj vad du vill arbeta med i det här passet.',
    name: 'Namn eller smeknamn', grade: 'Årskurs', subject: 'Ämne', topic: 'Område',
    start: 'Börja lära dig', gradeN: 'Årskurs {n}', resume: 'Fortsätt där du var',
    curriculum: 'Koppling till kursplanen', objectives: 'Lärandemål (MÄTARA:s tolkning)',
    officialExcerpt: 'Utdrag ur kursplanen', interpretation: 'MÄTARA:s tolkning',
    framework: 'Läroplan', cSubject: 'Ämne', stage: 'Stadium', area: 'Område',
    viewDashboard: 'Visa min översikt',
    submit: 'Svara', next: 'Nästa', attempt: 'Försök {a} av {m}',
    hint: 'Ledtråd', why: 'Varför blev det fel?', misconception: 'Trolig missuppfattning',
    solution: 'Förklaring', answer: 'Rätt svar', tryAgain: 'Försök igen. Du har {n} försök kvar.',
    yourAnswer: 'Ditt svar', recorded: 'Svaret är sparat',
    chooseOne: 'Välj ett alternativ.', selectAll: 'Markera minst ett alternativ.', fillIn: 'Fyll i svaret.',
    multiHelp: 'Markera alla som stämmer.',
    focus: 'Fokus för dig', review: 'Repetition', commonMistakes: 'Missuppfattningar från din kartläggning',
    factor: 'Dela varje del i {k}',
    reportTitle: 'Din behärskningsrapport', overall: 'Samlad bedömning',
    practiceT: 'Övning',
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
    masteryStatus: 'Behärskning', startedAt: 'startat {time}',
    resultsFrom: 'Resultat från pass {n}', resultsNote: 'Det här är det senaste avslutade passet. Pass {m} pågår fortfarande.',
    inProgressPhase: 'Pågår: {phase}', startAnother: 'Starta ett nytt pass',
    entryActive: 'Du har ett pågående pass. Fortsätt där du var, eller starta ett nytt pass.',
    repeatNew: 'Gör om (nytt pass)', initialCol: 'Kartläggning, rätt', finalCol: 'Slutprov, rätt', sessionCol: 'Pass',
  },
  ar: {
    loadFailed: 'تعذّر فتح MÄTARA.', tryLoading: 'حاول مرة أخرى',
    noTopics: 'لا توجد موضوعات متاحة لهذه المادة.',
    activity: 'جلسة التعلّم', skip: 'انتقل إلى المحتوى', scores: 'النتائج', unsupported: 'يتعذّر عرض هذا النشاط.',
    entryTitle: 'ابدأ التعلّم',
    entryLead: 'اختر ما تريد العمل عليه في هذه الجلسة.',
    name: 'الاسم أو اللقب', grade: 'الصف', subject: 'المادة', topic: 'الموضوع',
    start: 'ابدأ التعلّم', gradeN: 'الصف {n}', resume: 'تابع من حيث توقفت',
    curriculum: 'الصلة بالمنهج', objectives: 'أهداف التعلّم (تفسير MÄTARA)',
    officialExcerpt: 'مقتطف من المنهج', interpretation: 'تفسير MÄTARA',
    framework: 'المنهج', cSubject: 'المادة', stage: 'المرحلة', area: 'المجال',
    viewDashboard: 'عرض لوحتي',
    submit: 'أجب', next: 'التالي', attempt: 'المحاولة {a} من {m}',
    hint: 'تلميح', why: 'لماذا الإجابة خاطئة؟', misconception: 'فهم خاطئ محتمل',
    solution: 'الشرح', answer: 'الإجابة الصحيحة', tryAgain: 'حاول مرة أخرى. بقيت لك {n} محاولات.',
    yourAnswer: 'إجابتك', recorded: 'تم حفظ الإجابة',
    chooseOne: 'اختر إجابة.', selectAll: 'اختر خيارًا واحدًا على الأقل.', fillIn: 'اكتب الإجابة.',
    multiHelp: 'اختر كل ما ينطبق.',
    focus: 'تركيز لك', review: 'مراجعة', commonMistakes: 'أنماط الفهم الخاطئ من تقييمك الأولي',
    factor: 'قسّم كل جزء إلى {k}',
    reportTitle: 'تقرير إتقانك', overall: 'التقييم العام',
    practiceT: 'التدريب',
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
    masteryStatus: 'الإتقان', startedAt: 'بدأت {time}',
    resultsFrom: 'نتائج الجلسة {n}', resultsNote: 'هذه آخر جلسة مكتملة. الجلسة {m} ما زالت قيد التقدّم.',
    inProgressPhase: 'قيد التقدّم: {phase}', startAnother: 'ابدأ جلسة جديدة',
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
  return esc(value).replace(/(\d+|\?)\/(\d+|\?)/g, '<span class="frac" role="math" aria-label="$1/$2"><span aria-hidden="true">$1</span><span aria-hidden="true">$2</span></span>');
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
  try {
    await task();
  } catch (error) {
    if (state.view.type === 'loading') setView({ type: 'load-error' });
    fail(error);
  } finally {
    state.busy = false;
  }
}

// ---------------------------------------------------------------- navigation

function setView(view, keepScroll) {
  state.view = view;
  render();
  if (!keepScroll) window.scrollTo({ top: 0 });
  const target = view.type === 'answered' ? $('#next')
    : keepScroll && view.feedback ? $('.feedback') : $('#app h1');
  if (target) {
    target.tabIndex = -1;
    target.focus({ preventScroll: !keepScroll });
  }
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

async function resume(id = state.session) {
  if (!id) return goEntry();
  let payload;
  try {
    payload = await api('GET', `/api/sessions/${enc(id)}`);
  } catch (error) {
    if (error.status === 404) {
      if (id === state.session) {
        setSession(null);
        state.meta = null;
      }
      toast(ui('sessionGone'));
      return goEntry();
    }
    throw error;
  }
  return showPayload(payload);
}

async function showPayload(payload, keepScroll) {
  if (payload.session) {
    setSession(payload.session.id);
    rememberStudent(payload.session.student);
    state.meta = payload.session;
  }
  if (payload.screen.complete) return showReport(payload.session);
  setView({ type: 'screen', screen: payload.screen, feedback: payload.screen.feedback || null }, keepScroll);
}

async function showReport(session) {
  const report = await api('GET', `/api/sessions/${enc(session.id)}/report`);
  setView({ type: 'report', report, meta: session });
}

async function showDashboard(name) {
  const data = await api('GET', `/api/dashboard?student=${enc(name)}`);
  setView({ type: 'dashboard', data });
}

async function startSession(form) {
  return showPayload(await api('POST', '/api/sessions', form));
}

function repeatSession(meta) {
  return startSession({ student: meta.student, grade: meta.grade, subject: meta.engine, topic: meta.topic });
}

async function advance() {
  return showPayload(await api('POST', `/api/sessions/${enc(state.session)}/advance`));
}

async function submitAnswer(item, answer) {
  const previous = state.view.screen;
  $('#toast').hidden = true;
  const payload = await api('POST', `/api/sessions/${enc(state.session)}/respond`, { item: item.id, answer });
  const feedback = payload.screen.feedback || {};
  if (feedback.invalid) {
    state.view.validation = feedback.message;
    $('.fb-inline').textContent = tr(feedback.message);
  } else if (feedback.recorded) {
    toast(ui('recorded'), 'ok');
    return showPayload(payload);
  } else if (!payload.screen.feedback) {
    return showPayload(payload);
  } else if (feedback.retry) {
    return showPayload(payload, true);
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
  continue: (el) => busy(() => resume(el.dataset.session)),
  report: (el) => busy(() => showReport(state.view.data.sessions[Number(el.dataset.index)].session)),
  resume: () => busy(resume),
};

// ---------------------------------------------------------------- rendering

function render() {
  const root = document.documentElement;
  root.lang = state.lang;
  root.dir = state.lang === 'ar' ? 'rtl' : 'ltr';
  $$('.lang button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.lang === state.lang)));
  $('.skip-link').textContent = ui('skip');
  $('#foot').textContent = ui('footer');
  const dash = $('#nav-dashboard');
  dash.hidden = !state.student || state.view.type === 'dashboard';
  dash.textContent = ui('dashboard');
  const fresh = $('#nav-new');
  fresh.hidden = ['entry', 'loading', 'load-error'].includes(state.view.type);
  fresh.textContent = ui('newSession');

  const app = $('#app');
  const view = state.view;
  if (view.type === 'loading') app.innerHTML = `<p class="muted center" role="status">${esc(ui('loading'))}</p>`;
  else if (view.type === 'load-error') app.innerHTML = `<section class="card">
    <h1>${esc(ui('loadFailed'))}</h1>
    <button class="primary" type="button" data-action="resume">${esc(ui('tryLoading'))}</button></section>`;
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
  const steps = (screen.journey || []).map((step) => `<li class="step ${esc(step.state)}"
    ${step.state === 'current' ? 'aria-current="step"' : ''}>
    <span class="dot" aria-hidden="true"></span><span>${esc(tr(step.label))}</span></li>`).join('');
  return `<aside class="card journey">
    <p class="label">${esc(ui('activity'))}</p>
    <p class="journey-title">${esc(tr(screen.topic))}</p>
    ${steps ? `<ol aria-label="${esc(ui('activity'))}">${steps}</ol>` : ''}
  </aside>`;
}

function activityProgress(screen) {
  const progress = screen.progress;
  const label = tr(progress?.label);
  const phase = tr(screen.phase_label);
  return `<header class="activity-progress">
    ${phase ? `<span class="label">${esc(phase)}</span>` : ''}
    ${label && label !== phase ? `<span class="small">${esc(label)}</span>` : ''}
    ${progress?.show_bar && progress.total > 0
      ? `<progress max="${Number(progress.total)}" value="${Number(progress.done)}" aria-label="${esc(label || phase)}"></progress>` : ''}
  </header>`;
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
  const draft = state.view.draft || {};
  const name = draft.student ?? state.student ?? 'Sara';
  const active = Boolean(state.session && state.meta && !state.meta.complete);
  app.innerHTML = `<div class="entry">
    <section class="card">
      <h1 class="hero-title">${esc(ui('entryTitle'))}</h1>
      <p class="muted">${esc(ui('entryLead'))}</p>
      <form id="entry-form" class="form-grid">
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
    <aside class="card topic-card" id="topic-info"></aside>
  </div>`;

  const form = $('#entry-form');
  form.grade.value = draft.grade ?? '6';
  if (subjects.some((subject) => subject.id === draft.subject)) form.subject.value = draft.subject;
  const updateTopics = (selectedTopic) => {
    const subject = subjects.find((s) => s.id === form.subject.value);
    const topics = subject ? subject.topics : [];
    form.topic.innerHTML = topics.map((t) => `<option value="${esc(t.id)}">${esc(tr(t.title))} (${esc(ui('gradeN', { n: t.grade }))})</option>`).join('');
    if (topics.some((topic) => topic.id === selectedTopic)) form.topic.value = selectedTopic;
    form.topic.disabled = !topics.length;
    $('button[type="submit"]', form).disabled = !topics.length;
    updateInfo();
  };
  const updateInfo = () => {
    const subject = subjects.find((s) => s.id === form.subject.value);
    const topic = subject && subject.topics.find((t) => t.id === form.topic.value);
    $('#topic-info').innerHTML = topic ? `<h2>${esc(tr(topic.title))}</h2>${curriculumHtml(topic.curriculum)}${objectivesHtml(topic.objectives, topic.curriculum)}` : `<p>${esc(ui('noTopics'))}</p>`;
  };
  form.subject.addEventListener('change', () => updateTopics());
  form.topic.addEventListener('change', updateInfo);
  updateTopics(draft.topic);
  form.addEventListener('submit', (event) => {
    event.preventDefault();
    const data = Object.fromEntries(new FormData(form));
    if (!data.student.trim()) { form.student.focus(); return; }
    busy(() => startSession(data));
  });
}

function activityHtml(screen, body) {
  return `<div class="activity-layout">${journeyHtml(screen)}
    <section class="card activity-card">${activityProgress(screen)}${body}</section></div>`;
}

function renderScreen(app, view) {
  const screen = view.screen;
  let body;
  if (screen.kind === 'question') body = questionHtml(screen.item, view.feedback, false);
  else if (screen.kind === 'info') body = infoHtml(screen);
  else if (screen.kind === 'summary') body = summaryHtml(screen);
  else if (screen.kind === 'lesson') body = lessonHtml(screen);
  else if (screen.kind === 'explanation') body = explanationHtml(screen);
  else body = `<h1>${esc(tr(screen.title) || ui('unsupported'))}</h1>${actionButton(screen)}`;
  app.innerHTML = activityHtml(screen, body);
  if ($('#response-form')) wireQuestion(screen.item, view);
}

function renderAnswered(app, view) {
  app.innerHTML = activityHtml(view.screen, `${questionHtml(view.screen.item, null, true)}
    ${feedbackHtml(view.feedback)}
    <div class="actions"><button class="primary" type="button" data-action="next" id="next">${esc(ui('next'))}</button></div>`);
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
  const response = item.response;
  const control = response?.control;
  const supported = ['single', 'multiple', 'fields'].includes(control);
  const dis = disabled ? 'disabled' : '';
  let input = '';
  if (control === 'single' || control === 'multiple') {
    const options = item.options || [];
    const multiple = control === 'multiple';
    input = `<fieldset class="options ${options.some((o) => o.bar) ? 'grid' : ''}">
      <legend class="${multiple ? 'muted' : 'sr-only'}">${esc(ui(multiple ? 'multiHelp' : 'yourAnswer'))}</legend>
      ${options.map((o) => `<label class="option ${o.bar ? 'with-bar' : ''}">
        <span class="opt-row"><input type="${multiple ? 'checkbox' : 'radio'}" name="choice" value="${esc(o.id)}" ${dis}>
          <span>${rich(tr(o.label))}</span></span>${o.bar ? barHtml(o.bar, 'small') : ''}
      </label>`).join('')}</fieldset>`;
  } else if (control === 'fields') {
    input = `<div class="answer-fields ${response.layout === 'fraction' ? 'fraction-fields' : ''}">
      ${response.fields.map((field, index) => {
        const numeric = field.input_mode === 'numeric';
        const attributes = `name="field-${index}" dir="${numeric ? 'ltr' : 'auto'}" ${dis}`;
        return `<label><span>${esc(tr(field.label))}</span>
          ${field.multiline ? `<textarea rows="4" ${attributes}></textarea>`
            : `<input inputmode="${numeric ? 'numeric' : 'text'}" autocomplete="off" ${attributes}>`}</label>`;
      }).join('')}</div>`;
  }

  return `<div class="q-head">
    ${item.objective ? `<span class="chip">${esc(tr(item.objective.title))}</span>` : ''}
    ${item.max_attempts > 1 ? `<span class="small">${esc(ui('attempt', { a: item.attempt, m: item.max_attempts }))}</span>` : ''}</div>
    <h1 class="prompt">${rich(tr(item.prompt))}</h1>
    ${item.math ? `<div class="math" dir="ltr">${rich(item.math)}</div>` : ''}
    ${item.bars?.length ? `<div class="bars">${item.bars.map((bar) => barHtml(bar)).join('')}</div>` : ''}
    ${feedbackHtml(feedback)}
    ${!supported ? `<p>${esc(ui('unsupported'))}</p>` : disabled ? input
      : `<form id="response-form">${input}<p class="fb-inline" role="alert"></p>
        <div class="actions"><button class="primary" type="submit" id="submit">${esc(ui('submit'))}</button></div></form>`}`;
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

function normalizeDigits(value) {
  return value.replace(/[٠-٩۰-۹]/g, (digit) => String(digit.charCodeAt(0) & 15));
}

function wireQuestion(item, view) {
  const form = $('#response-form');
  $('.fb-inline', form).textContent = tr(view.validation);
  const controls = $$('input, textarea', form);
  controls.forEach((control, index) => {
    const draft = view.draft?.[index];
    if (draft != null) {
      if (control.name === 'choice') control.checked = draft;
      else control.value = draft;
    }
  });
  form.addEventListener('input', () => {
    view.validation = null;
    view.draft = controls.map((control) => control.name === 'choice' ? control.checked : control.value);
    $('.fb-inline', form).textContent = '';
  });
  form.addEventListener('submit', (event) => {
    event.preventDefault();
    const response = item.response;
    const choices = response.control !== 'fields';
    const values = choices ? new FormData(form).getAll('choice') : controls.map((control) => {
      const field = control.value.trim();
      return control.inputMode === 'numeric' ? normalizeDigits(field) : field;
    });
    if (!values.length || values.some((value) => !value)) {
      $('.fb-inline', form).textContent = ui(choices ? (response.control === 'multiple' ? 'selectAll' : 'chooseOne') : 'fillIn');
      return;
    }
    busy(() => submitAnswer(item, values.join(response.separator ?? '')));
  });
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
  const mis = r.misconceptions?.length
    ? r.misconceptions.map((m) => `<div class="mis-card"><strong>${esc(tr(m.misconception.name))}</strong>
        <span class="chip ${esc(m.status)}">${esc(tr(m.label))}</span>
        <p class="small">${esc(ui('seenIn', { a: m.initial, b: m.practice, c: m.final }))}</p>
        <p>${rich(tr(m.misconception.explanation))}</p></div>`).join('')
    : `<p class="muted">${esc(ui('noneMis'))}</p>`;
  app.innerHTML = `<section class="card">
      <div class="report-hero"><div>
        <h1>${esc(ui('reportTitle'))}</h1>
        <p class="muted"><bdi>${esc(state.view.meta?.student ?? '')}</bdi> · ${esc(tr(r.topic || state.view.meta?.topic))}</p>
        <p><span class="label">${esc(ui('overall'))}</span>${chip(r.overall, 'overall')}</p>
      </div><div>
        ${reportMetrics(r.metrics)}
        ${r.practice ? `<p class="small">${esc(ui('practiceT'))}: ${esc(ui('practiceLine', { items: r.practice.items, first: r.practice.first_try_correct }))}</p>` : ''}
      </div></div>
      <div class="actions"><button class="primary" type="button" data-action="dashboard">${esc(ui('dashboard'))}</button></div>
    </section>
    ${r.objectives?.length ? `<section class="card"><h2>${esc(ui('objectives'))}</h2>${objectiveRows(r, true)}</section>` : ''}
    ${r.strengths && r.weaknesses ? `<section class="card cols">
      <div><h2>${esc(ui('strengths'))}</h2>${listHtml(r.strengths)}</div>
      <div><h2>${esc(ui('weaknesses'))}</h2>${listHtml(r.weaknesses)}</div>
    </section>` : ''}
    ${r.misconceptions ? `<section class="card"><h2>${esc(ui('misconceptionsT'))}</h2>${mis}</section>` : ''}
    <section class="card">
      ${r.next_step ? `<div class="callout"><h2>${esc(ui('nextStep'))}</h2><p>${rich(tr(r.next_step))}</p></div>` : ''}
      ${r.rule ? `<h3 class="report-rule">${esc(ui('rule'))}</h3><p class="small">${esc(tr(r.rule))}</p>` : ''}
      ${curriculumHtml(r.curriculum)}
      <p class="small">${esc(tr(r.generated_by))}</p>
      <div class="actions">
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

function reportMetrics(metrics = []) {
  return (metrics || []).map(({ label, score }, index) =>
    meter(tr(label), score, index ? 'final' : '')).join('');
}

function sessionTitle(index, session) {
  return `${ui('attemptN', { n: index + 1 })} · ${ui('startedAt', { time: formatTime(session.started_at) })}`;
}

function renderDashboard(app, { student, sessions }) {
  const latest = sessions.at(-1);
  const completed = sessions.findLast((entry) => entry.report);
  const heading = `<h1>${esc(ui('dashTitle', { name: student }))}</h1>`;
  if (!latest) {
    app.innerHTML = `<section class="card">${heading}<p>${esc(ui('noSessions'))}</p>
      <button class="primary" type="button" data-action="entry">${esc(ui('newSession'))}</button></section>`;
    return;
  }

  const sessionCard = (entry, index, current) => {
    const { session, report } = entry;
    const label = tr(entry.phase_label);
    const status = report?.overall ? chip(report.overall) : `<span class="chip">${esc(
      session.complete ? ui('complete') : label ? ui('inProgressPhase', { phase: label }) : ui('inProgress')
    )}</span>`;
    const metrics = report?.metrics ?? entry.metrics ?? [];
    const action = report ? 'report' : 'continue';
    return `<article class="session-row">
      <div><h3>${esc(sessionTitle(index, session))}</h3>${status}
        ${metrics.length ? `<ul class="metric-list">${metrics.map(({ label, score }) =>
          `<li>${esc(scoreText(tr(label), score))}</li>`).join('')}</ul>` : ''}</div>
      <div class="actions">
        <button class="${current ? 'primary' : 'secondary'}" type="button" data-action="${action}"
          data-index="${index}" data-session="${esc(session.id)}">${esc(ui(report ? 'viewReport' : 'continue'))}</button>
        ${current ? `<button class="ghost" type="button" data-action="repeat" data-index="${index}">
          ${esc(ui(report ? 'repeatNew' : 'startAnother'))}</button>` : ''}</div></article>`;
  };

  app.innerHTML = `<section class="card dashboard-hero">${heading}
      <h2>${esc(ui('status'))}</h2>${sessionCard(latest, sessions.length - 1, true)}</section>
    ${completed ? `<section class="card"><h2>${esc(ui('resultsFrom', { n: sessions.indexOf(completed) + 1 }))}</h2>
      ${reportMetrics(completed.report.metrics)}
      ${completed.report.objectives?.length ? `<details class="dashboard-details">
        <summary>${esc(ui('objectives'))}</summary>${objectiveRows(completed.report, false)}</details>` : ''}
      ${completed.report.next_step ? `<div class="callout"><h3>${esc(ui('nextStep'))}</h3>
        <p>${rich(tr(completed.report.next_step))}</p></div>` : ''}</section>` : ''}
    ${sessions.length > 1 ? `<section class="card"><h2>${esc(ui('history'))}</h2>
      ${sessions.slice(0, -1).reverse().map((entry, index) => sessionCard(entry, sessions.length - 2 - index, false)).join('')}</section>` : ''}`;
}

// --------------------------------------------------------------------- start

$$('.lang button').forEach((button) => button.addEventListener('click', () => {
  const entry = $('#entry-form');
  if (entry) state.view.draft = Object.fromEntries(new FormData(entry));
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
