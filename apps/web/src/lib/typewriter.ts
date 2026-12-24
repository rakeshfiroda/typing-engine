/**
 * Hindi typewriter layouts, typed as Unicode.
 *
 * On a typewriter ि is struck before its letter and the reph (र्) after its
 * syllable, and many keys strike a half letter that ा completes. This puts the
 * result in Unicode order as you type.
 *
 * Remington GAIL key positions: Keyman "Remington GAIL (SIL)", © 2022-2026 SIL
 * Global, MIT licence. See THIRD_PARTY.md.
 */

type Keys = Record<string, string>;

const HALANT = '्';
const NUKTA = '़';
const SHORT_I = 'ि';
const REPH = 'र्';

/** The letter keys, which both layouts share. */
const shared: Keys = {
  v: 'अ', b: 'इ', m: 'उ', ',': 'ए',
  d: 'क', D: 'क्', '[': 'ख्', x: 'ग', X: 'ग्', '?': 'घ्',
  p: 'च', P: 'च्', N: 'छ', t: 'ज', T: 'ज्', '>': 'झ',
  V: 'ट', B: 'ठ', M: 'ड', '<': 'ढ', '.': 'ण्',
  r: 'त', R: 'त्', F: 'थ्', n: 'द', '/': 'ध्', u: 'न', U: 'न्',
  i: 'प', I: 'प्', Q: 'फ', c: 'ब', C: 'ब्', H: 'भ्', e: 'म', E: 'म्',
  ';': 'य', j: 'र', y: 'ल', Y: 'ल्', G: 'ळ', o: 'व', O: 'व्',
  "'": 'श्', '"': 'ष्', l: 'स', L: 'स्', g: 'ह',
  '{': 'क्ष्', J: 'श्र', K: 'ज्ञ', '}': 'द्व', ':': 'रू',
  k: 'ा', f: SHORT_I, h: 'ी', q: 'ु', w: 'ू', s: 'े', S: 'ै', W: 'ॅ', a: 'ं',
  z: '्र', Z: REPH, ']': ',', '@': '/',
};

const remingtonGail: Keys = {
  ...shared,
  A: 'ा', '`': NUKTA, '=': 'ृ', '+': HALANT, ')': 'ऋ', '#': 'ः',
  '(': 'त्र', '*': 'द्ध', '~': 'द्य',
  '!': '।', _: '.', '-': ';', '%': '-', '^': '‘', '&': '’', '\\': '(', '|': ')', $: '*',
};

const krutiDev: Keys = {
  ...shared,
  A: '।', '+': NUKTA, '`': 'ृ', '~': HALANT, _: 'ऋ', '%': 'ः',
  '=': 'त्र', ')': 'द्ध', '|': 'द्य', '#': 'रु',
  '-': '.', '&': '-', '^': '‘', '*': '’', '(': ';', '\\': '?', $: '+',
};

/** Kruti Dev glyphs without a key, by the character their Alt code gives. */
const krutiDevAltCodes: Keys = {
  '¡': 'ँ', '‚': 'ॉ', 'Å': 'ऊ', '³': 'ङ', '¥': 'ञ', '÷': 'झ्', '¶': 'फ्', '¸': 'य्', 'º': 'ह्',
  'ª': '्र', 'î': '्य', 'Ø': 'क्र', 'Ý': 'फ्र', 'ç': 'प्र', 'æ': 'द्र', 'ä': 'क्त', 'Ù': 'त्त्',
  'ô': 'क्क', 'ê': 'ट्ट', 'ë': 'ट्ठ', 'ì': 'ड्ड', 'ï': 'ड्ढ', 'í': 'द्द',
  'é': 'न्न', '™': 'न्न्', '±': `${REPH}ं`, 'à': 'ह्न', 'á': 'ह्य', 'â': 'हृ', 'ã': 'ह्म', '—': 'कृ', '–': 'दृ',
  'å': '०', 'ƒ': '१', '„': '२', '…': '३', '†': '४', '‡': '५', 'ˆ': '६', '‰': '७', 'Š': '८', '‹': '९',
  '¼': '(', '½': ')',
};

/** Two strikes that make one letter: [already there, struck now, result]. */
const joins: [string, string, string][] = [
  ['अ', 'ा', 'आ'], ['आ', 'े', 'ओ'], ['आ', 'ै', 'औ'], ['आ', 'ॅ', 'ऑ'],
  ['इ', REPH, 'ई'], ['उ', 'ु', 'ऊ'], ['ए', 'े', 'ऐ'], ['ए', 'ॅ', 'ऍ'],
  ['ा', 'े', 'ो'], ['ा', 'ै', 'ौ'], ['ा', 'ॅ', 'ॉ'],
  ['ॉ', 'ं', 'ाँ'], ['ॅ', 'ं', 'ँ'], ['ं', 'ॅ', 'ँ'], ['।', '।', '॥'], ['अ', 'ॉ', 'ऑ'],
];

const letter = `[क-ह]${NUKTA}?`;
const lastSyllable = new RegExp(`(?:${letter}${HALANT})*${letter}[ऀ-ःा-ौ]*$`);
const halfLetter = new RegExp(`${letter}${HALANT}$`);
const letterWithShortI = new RegExp(`${letter}${SHORT_I}$`);

/** Adds one strike to `text`, which holds no ि waiting for its letter. */
function strike(text: string, value: string): string {
  if (value === 'ा' && halfLetter.test(text)) return text.slice(0, -1);
  for (const [there, struck, result] of joins) {
    if (value === struck && text.endsWith(there)) return text.slice(0, -there.length) + result;
  }
  if (value === `${REPH}ं`) return strike(strike(text, REPH), 'ं');
  if (value === REPH) {
    const at = text.search(lastSyllable);
    return at < 0 ? text + REPH : text.slice(0, at) + REPH + text.slice(at);
  }
  if (value === NUKTA && halfLetter.test(text)) return text.slice(0, -1) + NUKTA + HALANT;
  if (value.startsWith(HALANT) && text.endsWith(HALANT)) return text + value.slice(1);
  return text + value;
}

export type TypewriterLayout = 'remington_gail' | 'krutidev';

export class Typewriter {
  readonly #keys: Keys;
  readonly #altCodes: Keys;
  readonly #erasesStrikes: boolean;
  /** The text whose last ि is still waiting for its letter. */
  #waiting: string | null = null;
  #strikes: { at: number; removed: string; added: string; waiting: string | null }[] = [];

  constructor(layout: TypewriterLayout) {
    const kruti = layout === 'krutidev';
    this.#keys = kruti ? krutiDev : remingtonGail;
    this.#altCodes = kruti ? krutiDevAltCodes : {};
    // The Kruti Dev font erases a strike; Unicode layouts erase a character.
    this.#erasesStrikes = kruti;
  }

  isAltCode(character: string): boolean {
    return Object.hasOwn(this.#altCodes, character);
  }

  get hasAltCodes(): boolean {
    return Object.keys(this.#altCodes).length > 0;
  }

  /** The text before the caret after a key, or `undefined` if unmapped. */
  press(key: string, before: string): string | undefined {
    const value = Object.hasOwn(this.#keys, key) ? this.#keys[key]! : this.#altCodes[key];
    if (value === undefined) return undefined;

    const waiting = before !== '' && before === this.#waiting;
    let after: string;
    let waits = false;
    if (value === SHORT_I) {
      after = before + SHORT_I;
      waits = true;
    } else if (waiting || ((value.startsWith(HALANT) || value === NUKTA) && letterWithShortI.test(before))) {
      // Work behind the ि, then put it back after the letter.
      after = strike(before.slice(0, -1), value) + SHORT_I;
      waits = after.endsWith(HALANT + SHORT_I);
    } else {
      after = strike(before, value);
    }

    let at = 0;
    while (at < before.length && before[at] === after[at]) at++;
    this.#strikes.push({ at, removed: before.slice(at), added: after.slice(at), waiting: this.#waiting });
    this.#waiting = waits ? after : null;
    return after;
  }

  /** The text before the caret with the last strike erased, if there is one. */
  erase(before: string): string | undefined {
    const last = this.#strikes.at(-1);
    if (!this.#erasesStrikes || !last) return undefined;
    if (before.length !== last.at + last.added.length || !before.endsWith(last.added)) return undefined;
    this.#strikes.pop();
    this.#waiting = last.waiting;
    return before.slice(0, last.at) + last.removed;
  }
}

/** Fewest Kruti Dev keys for each piece of text, Alt codes left out. */
const keyCosts = (() => {
  const costs = new Map<string, number>();
  const add = (text: string, cost: number) => {
    if (cost < (costs.get(text) ?? Infinity)) costs.set(text, cost);
  };
  for (const value of Object.values(krutiDev)) {
    add(value, 1);
    if (value.length > 1 && value.endsWith(HALANT) && value !== REPH) add(value.slice(0, -1), 2);
  }
  for (const [there, struck, result] of joins) add(result, costs.get(there)! + costs.get(struck)!);
  return costs;
})();

/**
 * Kruti Dev exams count the font's characters, one per key, not Unicode
 * characters: ख is two and त्र is one.
 */
export function krutiDevStrokes(text: string): number {
  const source = text.normalize('NFC');
  const best = [0];
  for (let end = 1; end <= source.length; end++) {
    // A character no key makes, such as a digit or a space, counts as one.
    let cost = keyCosts.has(source[end - 1]!) ? Infinity : best[end - 1]! + 1;
    for (const [piece, price] of keyCosts) {
      if (source.endsWith(piece, end)) cost = Math.min(cost, best[end - piece.length]! + price);
    }
    best.push(cost);
  }
  return best[source.length]!;
}

const usKeys: Record<string, string> = {
  Backquote: '`~', Minus: '-_', Equal: '=+', BracketLeft: '[{', BracketRight: ']}', Backslash: '\\|',
  Semicolon: ';:', Quote: '\'"', Comma: ',<', Period: '.>', Slash: '/?',
  ...Object.fromEntries([...')!@#$%^&*('].map((shifted, digit) => [`Digit${digit}`, digit + shifted])),
};

/** What a physical key types on a US keyboard, whatever layout is active. */
export function usKey(code: string, shift: boolean): string | undefined {
  const name = /^Key([A-Z])$/.exec(code)?.[1];
  if (name) return shift ? name : name.toLowerCase();
  return usKeys[code]?.[shift ? 1 : 0];
}

/** What Windows types for Alt and a number such as 0161. */
export function altCodeCharacter(digits: string): string | undefined {
  const byte = /^0\d{3}$/.test(digits) ? Number(digits) : 0;
  return byte > 31 && byte < 256 ? new TextDecoder('windows-1252').decode(Uint8Array.of(byte)) : undefined;
}
