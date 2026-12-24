<script lang="ts">
  import { onMount } from 'svelte';
  import type { Step } from './lib/engine';
  import type { Outcome, TestConfig } from './lib/exams';
  import { Follower } from './lib/follow';
  import { inscript } from './lib/inscript';
  import { rulesFor, testSeconds } from './lib/rules';
  import { Typewriter, altCodeCharacter, usKey } from './lib/typewriter';
  import { CorrectionGuard, clock, finishedWords, progress, type Progress } from './lib/typing';

  let {
    config,
    onfinish,
    onleave,
  }: { config: TestConfig; onfinish: (outcome: Outcome) => void; onleave: () => void } = $props();

  // A test's settings never change while it runs; App remounts for a new one.
  // svelte-ignore state_referenced_locally
  const { exam, language, passage, follow, keyboard } = config;
  // svelte-ignore state_referenced_locally
  const limit = testSeconds(config);
  // svelte-ignore state_referenced_locally
  const rules = rulesFor(config);
  const follower = follow ? new Follower(passage, rules, showPlace) : null;
  const guard = new CorrectionGuard(exam.backspace);
  const typewriter = keyboard === 'krutidev' || keyboard === 'remington_gail' ? new Typewriter(keyboard) : null;
  const lang = language === 'hindi' ? 'hi' : 'en';

  let count = 0;
  const paragraphs = passage
    .split(/\n+/)
    .filter((p) => p.trim())
    .map((p) => p.trim().split(/\s+/).map((text) => ({ text, index: count++ })));
  const minutes = Array.from({ length: limit / 60 + 1 }, (_, i) => i);

  let typed = '';
  let checked = '';
  let corrections = 0;
  let startedAt = 0;
  let done = false;
  let started = $state(false);
  let elapsed = $state(0);
  let notice = $state('');
  let place = $state.raw<Progress>({ next: 0, wrong: new Set() });

  let field: HTMLTextAreaElement;
  let source: HTMLElement;
  let dialog: HTMLDialogElement;
  let screen: HTMLElement;

  const secondsLeft = $derived(limit - elapsed);
  const announcement = $derived(
    secondsLeft <= 60 && limit > 60 ? 'One minute left' : started ? 'Test started' : '',
  );

  const backspaceText =
    exam.backspace === 'free' ? 'Backspace is on'
    : exam.backspace === 'off' ? 'Backspace is off'
    : `Backspace reaches ${exam.backspace} words back`;

  function tick() {
    if (!started || done) return;
    elapsed = Math.min(limit, (performance.now() - startedAt) / 1000);
    if (elapsed >= limit) finish();
  }

  function finish() {
    if (done) return;
    done = true;
    onfinish({ typed, elapsedSeconds: Math.max(elapsed, 0.1), corrections });
  }

  onMount(() => {
    field.focus({ preventScroll: true });
    const timer = setInterval(tick, 200);
    // iOS keeps the page full height behind its keyboard, so size to what shows.
    const viewport = window.visualViewport;
    const fit = () => {
      if (!viewport || viewport.scale > 1.01) return;
      screen.style.height = `${viewport.height}px`;
      window.scrollTo(0, 0);
    };
    fit();
    viewport?.addEventListener('resize', fit);
    return () => {
      clearInterval(timer);
      follower?.stop();
      viewport?.removeEventListener('resize', fit);
    };
  });

  const refusal =
    exam.backspace === 'off' ? 'Backspace is off in this exam' : `Only the last ${exam.backspace} words can change`;

  function oninput() {
    tick();
    if (done) return;
    const next = guard.accept(typed, field.value);
    if (next !== field.value) {
      field.value = next;
      field.setSelectionRange(next.length, next.length);
      notice = refusal;
      return;
    }
    record(next, next.length < typed.length);
  }

  function record(next: string, corrected: boolean) {
    notice = '';
    if (!started && next.trim()) {
      startedAt = performance.now();
      started = true;
    }
    if (corrected) corrections++;
    typed = next;
    if (follow) updatePlace();
  }

  /** Checks the finished words only: the one being typed is not wrong yet. */
  function updatePlace() {
    const finished = finishedWords(typed);
    if (finished === checked) return;
    checked = finished;
    follower?.update(finished, Math.max(elapsed, 1));
  }

  function showPlace(steps: Step[]) {
    place = progress(steps, count);
    const word = source.querySelector<HTMLElement>(`[data-i="${place.next}"]`);
    // Keep the current line second from the top. No animation: it follows keys.
    if (word) source.scrollTop = word.offsetTop - word.offsetHeight * 1.75;
  }

  function replaceBeforeCaret(text: string) {
    const { selectionStart, selectionEnd, value } = field;
    field.setRangeText(text, 0, selectionEnd, 'end');
    // Setting the text does not scroll to the caret as typing does.
    if (selectionStart === value.length) field.scrollTop = field.scrollHeight;
  }

  /** Types one key on the chosen Hindi keyboard. False if it has no such key. */
  function strike(key: string): boolean {
    const before = field.value.slice(0, field.selectionStart);
    const after = typewriter?.press(key, before);
    if (after === undefined) return false;
    tick();
    if (done) return true;
    if (!guard.canTypeAt(before.length)) {
      notice = refusal;
      return true;
    }
    replaceBeforeCaret(after);
    guard.compose(field.value);
    record(field.value, false);
    return true;
  }

  let altDigits = '';

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Alt') altDigits = '';
    // Windows builds Alt codes from the number pad only. Laptops need the top row.
    if (typewriter?.hasAltCodes && event.altKey && !event.ctrlKey && /^Digit\d$/.test(event.code)) {
      altDigits += event.code.slice(-1);
      event.preventDefault();
      return;
    }
    if (event.key === 'Tab' || event.ctrlKey || event.metaKey || event.altKey || event.isComposing) return;

    if (typewriter) {
      if (event.key === 'Backspace') {
        if (exam.backspace === 'off' || field.selectionStart !== field.selectionEnd) return;
        const erased = typewriter.erase(field.value.slice(0, field.selectionStart));
        if (erased === undefined) return;
        event.preventDefault();
        replaceBeforeCaret(erased);
        oninput();
        return;
      }
      const key = usKey(event.code, event.shiftKey);
      if (key !== undefined && strike(key)) event.preventDefault();
      return;
    }

    const text = keyboard === 'inscript' ? inscript(event.code, event.shiftKey) : undefined;
    if (text === undefined) return;
    event.preventDefault();
    replaceBeforeCaret(field.value.slice(0, field.selectionStart) + text);
    oninput();
  }

  function onkeyup(event: KeyboardEvent) {
    if (event.key !== 'Alt' || !altDigits) return;
    const character = altCodeCharacter(altDigits);
    altDigits = '';
    if (character && typewriter?.isAltCode(character)) strike(character);
  }

  /** Alt codes from the number pad arrive as ordinary text. */
  function onbeforeinput(event: InputEvent) {
    if (event.data && typewriter?.isAltCode(event.data) && strike(event.data)) event.preventDefault();
  }

  function refusePaste(event: Event) {
    event.preventDefault();
    notice = 'Pasting is off during the test';
  }
</script>

<main class="test" bind:this={screen}>
  <h1 class="visually-hidden">{exam.name} typing test</h1>
  <header>
    <p class="test-name">{exam.name}<span>{config.practiceMinutes ? 'Practice time' : 'Full time'}</span></p>
    <p class={['clock', { late: secondsLeft <= Math.min(60, limit / 4) }]} role="timer" aria-label="Time left">{clock(secondsLeft)}</p>
    <button class="secondary" type="button" onclick={() => dialog.showModal()}>Finish</button>
  </header>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <section class="source" bind:this={source} {lang} aria-label="Passage to type" tabindex="0">
    {#each paragraphs as words, p (p)}
      <p>
        {#each words as word (word.index)}<span
            data-i={word.index}
            class={follow ? { next: place.next === word.index, wrong: place.wrong.has(word.index) } : undefined}>{word.text}</span
          >{' '}{/each}
      </p>
    {/each}
  </section>

  <div class="ruler" aria-hidden="true">
    <div class="ticks" style:--quarters={minutes.length * 4 - 4}>
      {#each minutes as minute (minute)}<span style:left="{(minute / (limit / 60)) * 100}%">{minute}</span>{/each}
    </div>
    <div class="carriage" style:transform="translateX({(elapsed / limit) * 100}%)"></div>
  </div>

  <section class="platen">
    <label class="visually-hidden" for="typing">Type the passage here</label>
    <textarea
      id="typing"
      {lang}
      bind:this={field}
      {oninput}
      {onkeydown}
      {onkeyup}
      {onbeforeinput}
      onpaste={refusePaste}
      ondrop={refusePaste}
      placeholder={started ? '' : 'Start typing. The clock starts with your first key.'}
      aria-describedby="typing-status"
      autocomplete="off"
      autocapitalize="off"
      autocorrect="off"
      spellcheck="false"
      data-gramm="false"
    ></textarea>
  </section>
  <p id="typing-status" class="status" role="status">{notice || backspaceText}</p>
  <p class="visually-hidden" aria-live="polite">{announcement}</p>

  <dialog bind:this={dialog} aria-labelledby="finish-title" onclose={() => !done && field?.focus()}>
    <h2 id="finish-title">{started ? 'Finish the test now?' : 'Leave this test?'}</h2>
    <p>{started ? 'The clock is still running. You can’t come back to this attempt.' : 'You haven’t typed anything yet.'}</p>
    <div class="actions">
      {#if started}<button class="primary" type="button" onclick={finish}>Finish and mark</button>{/if}
      <button class="secondary" type="button" onclick={() => ((done = true), onleave())}>Leave without marking</button>
      <!-- svelte-ignore a11y_autofocus -->
      <button class="secondary" type="button" autofocus onclick={() => dialog.close()}>Keep typing</button>
    </div>
  </dialog>
</main>
