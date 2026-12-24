<script lang="ts">
  import { exams, type Keyboard, type Language, type TestConfig } from './lib/exams';
  import { passages } from './lib/passages';

  let { onstart }: { onstart: (config: TestConfig) => void } = $props();

  const OWN = 'own';
  const KEY = 'typing-test-setup';
  const defaults = {
    examId: exams[1]!.id as string,
    language: 'english' as Language,
    passageId: '',
    ownText: '',
    minutes: 0,
    follow: null as boolean | null,
    keyboard: 'inscript' as Keyboard,
    maxErrors: null as number | null,
  };

  function load(): typeof defaults {
    try {
      const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}');
      // Earlier versions saved a yes or no for Inscript.
      if (saved.inscript === false) saved.keyboard ??= 'system';
      delete saved.inscript;
      return { ...defaults, ...saved };
    } catch {
      return defaults;
    }
  }

  const keyboards: { id: Keyboard; name: string; hint: string }[] = [
    { id: 'inscript', name: 'Inscript', hint: 'Unicode. Types Hindi from an English keyboard.' },
    {
      id: 'remington_gail',
      name: 'Remington GAIL',
      hint: 'Unicode (Mangal). Type ि before its letter and the reph र् after it.',
    },
    {
      id: 'krutidev',
      name: 'Kruti Dev 010',
      hint: 'Kruti Dev keys and Alt codes, shown in a Unicode font. Speed counts Kruti Dev keystrokes.',
    },
    { id: 'system', name: 'My device’s Hindi keyboard', hint: 'Use this on a phone, or if Hindi is already set up.' },
  ];

  const form = $state(load());
  $effect(() => {
    const saved = JSON.stringify(form);
    try {
      localStorage.setItem(KEY, saved);
    } catch {
      // Private browsing: the choices just are not remembered.
    }
  });

  const exam = $derived(exams.find((e) => e.id === form.examId) ?? exams[0]!);
  const language = $derived(exam.languages.includes(form.language) ? form.language : exam.languages[0]!);
  const choices = $derived(passages.filter((p) => p.language === language));
  const passageId = $derived(
    form.passageId === OWN || choices.some((p) => p.id === form.passageId) ? form.passageId : choices[0]!.id,
  );
  const minutes = $derived(form.minutes < exam.minutes ? form.minutes : 0);
  const follow = $derived(form.follow ?? exam.marksErrors);
  const passage = $derived(
    passageId === OWN ? form.ownText.trim() : choices.find((p) => p.id === passageId)!.text,
  );
  const keyboard = $derived(keyboards.find((k) => k.id === form.keyboard) ?? keyboards[0]!);
  const words = $derived(passage ? passage.split(/\s+/).length : 0);

  let problem = $state('');
  let ownField = $state<HTMLTextAreaElement>();

  function submit(event: SubmitEvent) {
    event.preventDefault();
    problem =
      words === 0 ? 'Paste some text to type first.'
      : words > 3000 ? `That is ${words.toLocaleString('en-IN')} words. Use 3,000 or fewer.`
      : '';
    if (problem) {
      ownField?.focus();
      return;
    }
    onstart({
      exam,
      language,
      practiceMinutes: minutes || null,
      follow,
      passage,
      keyboard: language === 'hindi' ? keyboard.id : 'system',
      maxErrorPercent: exam.id === 'ssc_cgl' && Number.isFinite(form.maxErrors) ? form.maxErrors : null,
    });
  }
</script>

<main class="setup">
  <h1>Exam typing test</h1>
  <form class="sheet" onsubmit={submit} novalidate>
    <fieldset class="exams">
      <legend>Exam</legend>
      {#each exams as option (option.id)}
        <label>
          <input
            type="radio"
            name="exam"
            value={option.id}
            checked={exam.id === option.id}
            onchange={() => {
              form.examId = option.id;
              form.follow = null;
            }}
          />
          <span class="exam-name">{option.name}</span>
          <span class="exam-time">{option.minutes} min</span>
          <span class="exam-rule">{option.rule}</span>
        </label>
      {/each}
    </fieldset>

    <div class="options">
      <fieldset>
        <legend>Language</legend>
        <div class="segments">
          {#each exam.languages as option (option)}
            <label>
              <input
                type="radio"
                name="language"
                checked={language === option}
                onchange={() => (form.language = option)}
              />
              <span lang={option === 'hindi' ? 'hi' : 'en'}>{option === 'hindi' ? 'हिन्दी' : 'English'}</span>
            </label>
          {/each}
        </div>
      </fieldset>

      <fieldset>
        <legend>Time</legend>
        <div class="segments">
          {#each [1, 2, 5, 10].filter((m) => m < exam.minutes) as option (option)}
            <label>
              <input type="radio" name="minutes" checked={minutes === option} onchange={() => (form.minutes = option)} />
              <span>{option} min</span>
            </label>
          {/each}
          <label>
            <input type="radio" name="minutes" checked={minutes === 0} onchange={() => (form.minutes = 0)} />
            <span>Full {exam.minutes} min</span>
          </label>
        </div>
      </fieldset>

      {#if language === 'hindi'}
        <div class="field">
          <label for="keyboard">Hindi keyboard</label>
          <select
            id="keyboard"
            value={keyboard.id}
            aria-describedby="keyboard-hint"
            onchange={(e) => (form.keyboard = e.currentTarget.value as Keyboard)}
          >
            {#each keyboards as option (option.id)}<option value={option.id}>{option.name}</option>{/each}
          </select>
          <small id="keyboard-hint">{keyboard.hint}</small>
        </div>
      {/if}

      <div class="field">
        <label for="passage">Passage</label>
        <select
          id="passage"
          value={passageId}
          onchange={(e) => {
            form.passageId = e.currentTarget.value;
            problem = '';
          }}
        >
          {#each choices as option (option.id)}
            <option value={option.id}>{option.title} ({option.text.split(/\s+/).length} words)</option>
          {/each}
          <option value={OWN}>My own text</option>
        </select>
      </div>

      {#if passageId === OWN}
        <div class="field">
          <label for="own-text">Your text</label>
          <textarea
            id="own-text"
            rows="5"
            bind:this={ownField}
            bind:value={form.ownText}
            aria-invalid={problem !== ''}
            aria-describedby="own-problem"
          ></textarea>
          <p id="own-problem" class="problem" aria-live="polite">{problem}</p>
        </div>
      {/if}

      {#if exam.id === 'ssc_cgl'}
        <div class="field">
          <label for="max-errors">Highest mistake % allowed for your post</label>
          <input
            id="max-errors"
            type="number"
            inputmode="decimal"
            min="0"
            max="100"
            step="any"
            placeholder="Leave empty for no pass mark"
            bind:value={form.maxErrors}
          />
        </div>
      {/if}

      <label class="check">
        <input type="checkbox" checked={follow} onchange={(e) => (form.follow = e.currentTarget.checked)} />
        <span>
          Mark my place and wrong words
          <small>{exam.marksErrors ? 'The exam may do this.' : 'Practice help. The exam does not do this.'}</small>
        </span>
      </label>

      <button class="primary" type="submit">Start test</button>
      <p class="note">
        The clock starts with your first key. Rules come from public guides, so check your exam’s official notice.
      </p>
    </div>
  </form>
</main>
