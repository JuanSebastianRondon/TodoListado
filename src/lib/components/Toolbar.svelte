<script lang="ts">
  import type { Counts, Filter } from "../types";

  type Props = {
    filter: Filter;
    onFilter: (filter: Filter) => void;
    counts: Counts;
  };

  let { filter, onFilter, counts }: Props = $props();
</script>

<div class="toolbar" role="group" aria-label="Filtrar tareas">
  <button
    type="button"
    class:active={filter === "all"}
    aria-pressed={filter === "all"}
    onclick={() => onFilter("all")}
  >
    Todas <span class="count">{counts.total}</span>
  </button>
  <button
    type="button"
    class:active={filter === "active"}
    aria-pressed={filter === "active"}
    onclick={() => onFilter("active")}
  >
    Pendientes <span class="count">{counts.pending}</span>
  </button>
  <button
    type="button"
    class:active={filter === "completed"}
    aria-pressed={filter === "completed"}
    onclick={() => onFilter("completed")}
  >
    Completadas <span class="count">{counts.completed}</span>
  </button>
</div>

<style>
  .toolbar {
    display: flex;
    gap: 0.25rem;
    padding: 0.25rem;
    background: var(--surface-muted);
    border-radius: var(--radius-lg);
  }

  button {
    flex: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.4rem;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 0.9rem;
    padding: 0.45rem 0.5rem;
    border-radius: var(--radius);
    cursor: pointer;
  }

  button:hover {
    background: color-mix(in srgb, var(--surface) 60%, transparent);
  }

  button.active {
    background: var(--surface);
    font-weight: 600;
    box-shadow: var(--shadow-sm);
  }

  .count {
    font-variant-numeric: tabular-nums;
    color: var(--text-muted);
    font-size: 0.85em;
  }
</style>