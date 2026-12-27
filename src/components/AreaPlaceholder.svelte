<script lang="ts">
  let { title, hint }: { title: string; hint: string } = $props();
</script>

<section class="area-placeholder" aria-label={title} data-testid={`area-${title}`}>
  <h2>{title}</h2>
  <p class="muted">{hint}</p>
</section>

<style>
  .area-placeholder {
    grid-area: main;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 32px;
    text-align: center;
    min-width: 0;
    min-height: 0;
    background: var(--panel);
  }
  h2 {
    margin: 0;
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .muted {
    color: var(--muted);
    font-size: 13.5px;
    margin: 0;
  }
</style>