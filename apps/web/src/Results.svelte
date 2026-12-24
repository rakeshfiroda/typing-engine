<script lang="ts">
  import type { Step } from './lib/engine';
  import type { Outcome, TestConfig } from './lib/exams';
  import { mark } from './lib/rules';
  import { clock } from './lib/typing';

  let {
    config,
    outcome,
    onretry,
    onchange,
  }: { config: TestConfig; outcome: Outcome; onretry: () => void; onchange: () => void } = $props();

  const lang = $derived(config.language === 'hindi' ? 'hi' : 'en');
  const { report, rules, stoppedEarly } = $derived(mark(config, outcome));
  const verdict = $derived(report.verdict);

  const number = (value: number, digits = 1) =>
    value.toLocaleString('en-IN', { maximumFractionDigits: digits });

  const reasons = {
    net_speed: 'Net speed is too low.',
    error_percent: 'Too many mistakes.',
    passage_unfinished: 'The passage must be typed to its end at least once.',
  };
  const headline = $derived(
    stoppedEarly ? 'Stopped early'
    : verdict.status === 'qualified' ? 'You would qualify'
    : verdict.status === 'not_qualified' ? 'Not qualified yet'
    : verdict.status === 'insufficient_attempt' ? 'Too little typed'
    : 'Test finished',
  );
  const explanation = $derived(
    stoppedEarly ? 'There is no pass or fail because time was left and the passage was not finished.'
    : verdict.status === 'not_qualified' ? verdict.reasons.map((r) => reasons[r]).join(' ')
    : verdict.status === 'insufficient_attempt'
      ? `This test needs at least ${number(rules.qualification.min_strokes ?? 0)} keystrokes.`
    : verdict.status === 'not_assessed' ? 'No pass mark is set for this exam.'
    : 'Your speed and mistakes are within this exam’s limits.',
  );

  const charged = $derived(Math.max(0, report.total_errors - report.forgiven_errors));
  const facts = $derived([
    ['Speed before mistakes', `${number(report.gross_wpm)} WPM`],
    ['Mistakes', `${report.full_errors} full, ${report.half_errors} half`],
    ['Mistake share', `${number(report.error_percent, 2)}%`],
    ['Words right', `${report.correct_words} of ${report.typed_words}`],
    ['Keystrokes', number(report.strokes)],
    ['Corrections', number(outcome.corrections)],
  ]);

  const kinds: Record<Exclude<Step['kind'], 'correct'>, string> = {
    case: 'Capital letter',
    punctuation: 'Punctuation',
    case_and_punctuation: 'Capital and punctuation',
    letter_swap: 'Letters swapped',
    incomplete: 'Word not finished',
    spelling: 'Spelling',
    substitution: 'Wrong word',
    omission: 'Word skipped',
    addition: 'Extra word',
    repetition: 'Word repeated',
    missing_space: 'Space missing',
    split_word: 'Word split',
    word_swap: 'Words swapped',
  };
  const cost = (full: number, half: number) =>
    [full && `${full} full`, half && `${half} half`].filter(Boolean).join(', ') || 'not counted';

  const tally = $derived.by(() => {
    const groups = new Map<string, { count: number; full: number; half: number }>();
    for (const step of report.steps) {
      if (step.kind === 'correct') continue;
      const group = groups.get(kinds[step.kind]) ?? { count: 0, full: 0, half: 0 };
      groups.set(kinds[step.kind], group);
      group.count++;
      group.full += step.full;
      group.half += step.half;
    }
    return [...groups].sort((a, b) => b[1].count - a[1].count);
  });
</script>

<main class="results">
  <div class="sheet">
    <header>
      <div>
        <h1>{headline}</h1>
        <p>{explanation}</p>
        <p class="test-line">
          {config.exam.name}{config.practiceMinutes ? ' practice' : ''}, {clock(outcome.elapsedSeconds)} used of {clock(rules.duration_secs)}
        </p>
      </div>
      <p class="speed">
        <strong>{number(report.net_wpm)}</strong>
        <span>
          WPM net speed
          {#if rules.qualification.min_net_wpm}<br />{rules.qualification.min_net_wpm} needed{/if}
        </span>
      </p>
    </header>

    <dl class="facts">
      {#each facts as [name, value] (name)}<div><dt>{name}</dt><dd>{value}</dd></div>{/each}
    </dl>

    {#if rules.speed.words_per_error > 0}
      <p class="working">
        {number(report.strokes)} keystrokes make {number(report.strokes / 5)} words.
        {#if charged > 0}
          {number(charged)} counted {charged === 1 ? 'mistake takes' : 'mistakes take'} away {number(charged * rules.speed.words_per_error)}
          words{#if report.forgiven_errors > 0}, after {number(report.forgiven_errors)} forgiven{/if}.
        {:else}
          No words were taken away{#if report.forgiven_errors > 0}: {number(report.forgiven_errors)} forgiven{/if}.
        {/if}
      </p>
    {/if}

    <div class="actions">
      <button class="primary" type="button" onclick={onretry}>Try again</button>
      <button class="secondary" type="button" onclick={onchange}>Change test</button>
    </div>

    {#if tally.length}
      <section aria-labelledby="mistakes-title">
        <h2 id="mistakes-title">Your mistakes</h2>
        <ul class="tally">
          {#each tally as [name, group] (name)}
            <li><span>{name}</span><strong>{group.count}</strong><small>{cost(group.full, group.half)}</small></li>
          {/each}
        </ul>
      </section>
    {/if}

    <section aria-labelledby="copy-title">
      <h2 id="copy-title">Marked copy</h2>
      {#if tally.length}
        <p class="key"><del>Struck words</del> are what you typed. <ins>Underlined words</ins> are what the passage says.</p>
      {/if}
      <p class="copy" {lang}>
        {#each report.steps as step, i (i)}{#if step.kind === 'correct'}{step.typed.join(' ')}{:else}<span
              class="slip"
              title="{kinds[step.kind]}: {cost(step.full, step.half)}"
              >{#if step.typed.length}<del>{step.typed.join(' ')}</del>{/if}{#if step.typed.length && step.expected.length}{' '}{/if}{#if step.expected.length}<ins
                  >{step.expected.join(' ')}</ins
                >{/if}</span
            >{/if}{' '}{/each}
      </p>
    </section>
  </div>
</main>
