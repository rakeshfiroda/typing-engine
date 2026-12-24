import { convert } from 'legacy-font-converter';
import { describe, expect, it } from 'vitest';
import { passages } from './passages';
import { Typewriter, altCodeCharacter, krutiDevStrokes, usKey, type TypewriterLayout } from './typewriter';
import { CorrectionGuard } from './typing';

function type(layout: TypewriterLayout, keys: string): string {
  const machine = new Typewriter(layout);
  return [...keys].reduce((text, key) => machine.press(key, text) ?? text + key, '').normalize('NFC');
}

const hindi = passages.filter((p) => p.language === 'hindi').map((p) => p.text.normalize('NFC'));
const words = [...new Set([
  ...hindi.join(' ').split(/\s+/),
  // Harder spellings than the passages have.
  ...'कार्यालय कृषि कृपया आशीर्वाद सर्वोत्तम वर्षा धर्मों निर्णय विद्यार्थियों ज्ञान श्रीमान राष्ट्रीय क्षेत्र क्षति त्रुटि शक्ति स्थिति बुद्धि प्रसिद्ध उच्च संस्कृति लड़की पढ़ाई ज़रूरत फ़िल्म ऑफिस ऋषि दुःख चाँद मूर्ति आर्थिक मार्मिक वैज्ञानिक ऐतिहासिक औद्योगिक ईंट ऊँचा अद्वितीय मिट्टी चिट्ठियाँ द्वितीय व्यक्तियों'.split(' '),
])].map((w) => w.normalize('NFC'));

/** The converter's Kruti Dev text for a word is also its key sequence. */
const krutiKeys = (word: string) => convert(word, { from: 'unicode', to: 'krutidev' }) as string;

describe('Kruti Dev', () => {
  it('types every word from the keys an independent converter gives', () => {
    const wrong = words.map((w) => [w, krutiKeys(w), type('krutidev', krutiKeys(w))]).filter(([w, , got]) => w !== got);
    expect(wrong).toEqual([]);
  });

  it('erases one strike at a time', () => {
    const machine = new Typewriter('krutidev');
    const steps = [''];
    for (const key of 'fLFkfr') steps.push(machine.press(key, steps.at(-1)!)!);
    expect(steps.at(-1)).toBe('स्थिति');
    for (let i = steps.length - 1; i > 0; i--) expect(machine.erase(steps[i]!)).toBe(steps[i - 1]);
    expect(machine.press('d', machine.press('f', '')!)).toBe('कि');
  });

  it('counts keys as the font does', () => {
    expect(['ख', 'त्र', 'कि', 'कार्य', 'ओ', 'क्ष', 'का ख'].map(krutiDevStrokes)).toEqual([2, 1, 2, 4, 3, 2, 5]);
  });
});

describe('Remington GAIL', () => {
  /** Kruti Dev keys that sit elsewhere on GAIL, and Alt codes spelled out. */
  const moved: Record<string, string> = {
    '+': '`', '`': '=', '=': '(', A: '!', ')': '*', '|': '~', '~': '+', _: ')', '%': '#', '-': '_', '&': '%', '#': 'jq',
    '‚': 'kW', '¡': 'Wa', 'ª': 'z', 'Ø': 'Dz', 'ç': 'Iz', 'æ': 'nz', 'ä': 'Dr', 'Ù': 'RR', '—': 'd=', 'î': '+;',
    'ê': 'V+V', 'ë': 'V+B', 'í': 'n+n', 'ã': 'g+e', 'á': 'g+;', 'à': 'g+u', 'º': 'g+', '¶': 'Q+', 'Å': 'mq', '–': 'n=', '÷': '>+', '¸': ';+', 'ì': 'M+M', 'ô': 'Dd', 'Ý': 'Q+z', 'é': 'Uu', '±': 'Za',
  };
  it('types every word', () => {
    const keys = (w: string) => [...krutiKeys(w)].map((k) => moved[k] ?? k).join('');
    const wrong = words.map((w) => [w, keys(w), type('remington_gail', keys(w))]).filter(([w, , got]) => w !== got);
    expect(wrong).toEqual([]);
  });
});

it('reads keys by position and Windows Alt codes', () => {
  expect([usKey('KeyA', false), usKey('KeyA', true), usKey('Digit9', true), usKey('Quote', true), usKey('Numpad1', false)])
    .toEqual(['a', 'A', '(', '"', undefined]);
  expect(['0161', '0130', '161', '0999'].map(altCodeCharacter)).toEqual(['¡', '‚', undefined, undefined]);
});

it('building a letter is not a correction, even with backspace off', () => {
  const guard = new CorrectionGuard('off');
  guard.compose('अ');
  guard.compose('आ');
  expect(guard.accept('आ', '')).toBe('आ');
  expect(guard.canTypeAt(0)).toBe(false);
  expect(guard.canTypeAt(1)).toBe(true);
});
