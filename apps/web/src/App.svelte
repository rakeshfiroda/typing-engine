<script lang="ts">
  import type { Outcome, TestConfig } from './lib/exams';
  import Setup from './Setup.svelte';
  import Test from './Test.svelte';
  import Results from './Results.svelte';

  type View =
    | { name: 'setup' }
    | { name: 'test'; config: TestConfig; attempt: number }
    | { name: 'results'; config: TestConfig; outcome: Outcome };

  let view = $state.raw<View>({ name: 'setup' });
  let attempt = 0;

  function show(next: View) {
    view = next;
    scrollTo(0, 0);
  }
  const start = (config: TestConfig) => show({ name: 'test', config, attempt: ++attempt });
</script>

{#if view.name === 'setup'}
  <Setup onstart={start} />
{:else if view.name === 'test'}
  {const config = $derived(view.config)}
  {#key view.attempt}
    <Test
      {config}
      onfinish={(outcome) => show({ name: 'results', config, outcome })}
      onleave={() => show({ name: 'setup' })}
    />
  {/key}
{:else}
  {const config = $derived(view.config)}
  <Results
    {config}
    outcome={view.outcome}
    onretry={() => start(config)}
    onchange={() => show({ name: 'setup' })}
  />
{/if}
