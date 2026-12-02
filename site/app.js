const SUPPORTED = ['en', 'pt', 'es', 'fr', 'de', 'nl', 'ru', 'zh'];
const STORAGE_KEY = 'pekwaab.site.lang';

function detectLanguage() {
  const saved = window.localStorage.getItem(STORAGE_KEY);
  if (saved !== null && SUPPORTED.includes(saved)) {
    return saved;
  }
  for (const tag of navigator.languages ?? [navigator.language]) {
    const base = tag.toLowerCase().split('-')[0];
    if (SUPPORTED.includes(base)) {
      return base;
    }
  }
  return 'en';
}

async function load(language) {
  const response = await fetch(`locales/${language}.json`, { cache: 'no-cache' });
  if (!response.ok) {
    throw new Error(`missing locale ${language}`);
  }
  return response.json();
}

function apply(messages, language) {
  document.documentElement.lang = language;
  document.title = messages.page_title;
  const description = document.querySelector('meta[name="description"]');
  if (description !== null) {
    description.setAttribute('content', messages.page_description);
  }
  for (const node of document.querySelectorAll('[data-i18n]')) {
    const key = node.dataset.i18n;
    if (typeof messages[key] === 'string') {
      node.textContent = messages[key];
    }
  }
  // Carry the site language into the app so the first screen is already translated.
  for (const link of document.querySelectorAll('a[href^="https://app.pekwaab.com"]')) {
    const url = new URL(link.href);
    url.searchParams.set('lang', language);
    link.href = url.toString();
  }
}

const select = document.querySelector('#language');
let current = detectLanguage();
select.value = current;

async function switchTo(language) {
  try {
    const messages = await load(language);
    apply(messages, language);
    window.localStorage.setItem(STORAGE_KEY, language);
    current = language;
  } catch (error) {
    if (language !== 'en') {
      await switchTo('en');
    } else {
      console.error(error);
    }
  }
}

select.addEventListener('change', () => {
  void switchTo(select.value);
});

void switchTo(current);
