#!/usr/bin/env node
/**
 * Fails when a locale misses or adds keys, leaves a placeholder out, or keeps an English value
 * where a real translation is expected.
 *
 * The locale files are plain TypeScript objects. Instead of adding a runtime dependency, this
 * script strips types with the already-installed `typescript` package and imports each object.
 */
import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const I18N_DIR = path.join(ROOT, 'src', 'i18n');
const EXPECTED_LANGUAGES = ['en', 'pt', 'es', 'fr', 'de', 'nl', 'ru', 'zh'];
const PLURAL_BASES = ['app.synced', 'hazards.count', 'offline.failedReports'];
const PLURAL_CATEGORIES = ['one', 'few', 'many', 'other'];

/**
 * Identical values that are correct in the target language: technical unit symbols, shared
 * cognates and proper nouns. Everything else must differ from English.
 */
const IDENTICAL_ALLOWED = new Set([
  'pt:common.altitude',
  'fr:common.altitude',
  'fr:common.distance',
  'fr:route.destination',
  'pt:route.latitude',
  'pt:route.longitude',
  'fr:route.latitude',
  'fr:route.longitude',
  'fr:hazard.kind.accident',
  'pt:hazard.kind.animal',
  'es:hazard.kind.animal',
  'fr:hazard.kind.animal',
  'de:route.panel',
  'nl:route.panel',
  'de:vehicle.kind.hybrid',
]);

function allowedIdentical(language, key) {
  return key.startsWith('unit.') || IDENTICAL_ALLOWED.has(`${language}:${key}`);
}

async function loadDictionary(file) {
  const source = readFileSync(file, 'utf8');
  const { outputText } = ts.transpileModule(source, {
    fileName: file,
    compilerOptions: {
      target: ts.ScriptTarget.ES2022,
      module: ts.ModuleKind.ESNext,
      verbatimModuleSyntax: false,
    },
  });
  if (/^\s*import\s/m.test(outputText)) {
    throw new Error(
      `${path.relative(ROOT, file)} has a runtime import; locale files must only import types`,
    );
  }
  const encoded = Buffer.from(outputText, 'utf8').toString('base64');
  const module = await import(`data:text/javascript;base64,${encoded}`);
  return module.default;
}

function placeholders(value) {
  return [...value.matchAll(/\{([a-zA-Z0-9_]+)\}/g)].map((match) => match[1]).sort();
}

function languageFiles() {
  return readdirSync(I18N_DIR)
    .filter((name) => /^[a-z]{2}\.ts$/.test(name))
    .map((name) => name.slice(0, -3))
    .sort();
}

const failures = [];
function fail(message) {
  failures.push(message);
}

const found = languageFiles();
for (const language of EXPECTED_LANGUAGES) {
  if (!found.includes(language)) {
    fail(`missing locale file src/i18n/${language}.ts`);
  }
}
for (const language of found) {
  if (!EXPECTED_LANGUAGES.includes(language)) {
    fail(
      `unexpected locale file src/i18n/${language}.ts; add it to EXPECTED_LANGUAGES and the selector`,
    );
  }
}

const en = await loadDictionary(path.join(I18N_DIR, 'en.ts'));
if (typeof en !== 'object' || en === null || Array.isArray(en)) {
  fail('src/i18n/en.ts must export a default object');
  report();
}

const enKeys = Object.keys(en).sort();

for (const base of PLURAL_BASES) {
  for (const category of PLURAL_CATEGORIES) {
    const key = `${base}.${category}`;
    if (!(key in en)) {
      fail(`en.ts is missing plural key ${key}`);
      continue;
    }
    if (!placeholders(en[key]).includes('count')) {
      fail(`en.ts plural key ${key} must contain {count}`);
    }
  }
}

for (const language of EXPECTED_LANGUAGES) {
  if (!found.includes(language)) {
    continue;
  }
  const file = path.join(I18N_DIR, `${language}.ts`);
  let dictionary;
  try {
    dictionary = await loadDictionary(file);
  } catch (error) {
    fail(`${path.relative(ROOT, file)}: ${error instanceof Error ? error.message : error}`);
    continue;
  }
  if (typeof dictionary !== 'object' || dictionary === null || Array.isArray(dictionary)) {
    fail(`src/i18n/${language}.ts must export a default object`);
    continue;
  }

  const keys = Object.keys(dictionary).sort();
  const missing = enKeys.filter((key) => !keys.includes(key));
  const extra = keys.filter((key) => !enKeys.includes(key));
  if (missing.length > 0) {
    fail(`${language} is missing ${missing.length} key(s): ${missing.join(', ')}`);
  }
  if (extra.length > 0) {
    fail(`${language} has ${extra.length} extra key(s): ${extra.join(', ')}`);
  }

  for (const key of enKeys) {
    const value = dictionary[key];
    if (typeof value !== 'string' || value.trim() === '') {
      fail(`${language}: ${key} must be a non-empty string`);
      continue;
    }
    const expectedPlaceholders = placeholders(en[key]).join(',');
    const actualPlaceholders = placeholders(value).join(',');
    if (expectedPlaceholders !== actualPlaceholders) {
      fail(
        `${language}: ${key} has placeholders {${actualPlaceholders}} but en.ts has {${expectedPlaceholders}}`,
      );
    }
    if (language !== 'en' && value === en[key] && !allowedIdentical(language, key)) {
      fail(`${language}: ${key} is still the English text "${value}"`);
    }
  }
}

report();

function report() {
  if (failures.length > 0) {
    console.error(`i18n check failed (${failures.length} problem(s)):`);
    for (const failure of failures) {
      console.error(`  - ${failure}`);
    }
    process.exit(1);
  }
  console.log(
    `i18n check passed: ${enKeys.length} keys across ${EXPECTED_LANGUAGES.length} languages ` +
      `(${EXPECTED_LANGUAGES.join(', ')}).`,
  );
}
