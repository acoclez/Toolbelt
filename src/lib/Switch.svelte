<script lang="ts">
  // Controlled: the parent flips `checked` only once the change is saved.
  let { checked, label, onchange }: { checked: boolean; label: string; onchange: (v: boolean) => void } = $props()
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="relative h-4 w-7 shrink-0 rounded-full transition-colors duration-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-500 {checked
    ? 'bg-amber-500'
    : 'bg-neutral-300 dark:bg-neutral-600'}"
  onclick={() => onchange(!checked)}
>
  <span class="absolute top-0.5 size-3 rounded-full bg-white transition-[left] duration-100 {checked ? 'left-3.5' : 'left-0.5'}"></span>
</button>
