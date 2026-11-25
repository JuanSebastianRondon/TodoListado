<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "./lib/api/tasks";
  import EmptyState from "./lib/components/EmptyState.svelte";
  import TaskItem from "./lib/components/TaskItem.svelte";
  import Toolbar from "./lib/components/Toolbar.svelte";
  import type { Board, Filter } from "./lib/types";

  let board = $state<Board>({
    tasks: [],
    counts: { total: 0, pending: 0, completed: 0 },
  });
  let filter = $state<Filter>("all");
  let draft = $state("");
  let inputEl = $state<HTMLInputElement | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);

  async function load() {
    try {
      error = null;
      board = await api.listTasks(filter);
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    load();
  });

  async function changeFilter(next: Filter) {
    if (next === filter) return;
    filter = next;
    await load();
  }

  async function addTask(event: SubmitEvent) {
    event.preventDefault();
    const title = draft.trim();
    if (!title) return;

    try {
      error = null;
      await api.createTask(title);
      draft = "";
      await load();
      await tick();
      inputEl?.focus();
    } catch (e) {
      error = String(e);
    }
  }

  async function toggleTask(id: number) {
    const task = board.tasks.find((t) => t.id === id);
    if (!task) return;

    try {
      error = null;
      await api.setTaskCompleted(id, !task.completed);
      await load();
    } catch (e) {
      error = String(e);
    }
  }

  async function deleteTask(id: number) {
    try {
      error = null;
      await api.deleteTask(id);
      await load();
    } catch (e) {
      error = String(e);
    }
  }
</script>

<main class="app">
  <h1>TodoListado</h1>

  <form class="task-form" onsubmit={addTask}>
    <label class="sr-only" for="new-task">Nueva tarea</label>
    <input
      id="new-task"
      bind:this={inputEl}
      bind:value={draft}
      placeholder="¿Qué hay que hacer?"
      autocomplete="off"
      maxlength="200"
      disabled={loading}
    />
    <button type="submit" disabled={loading || !draft.trim()}>Agregar</button>
  </form>

  <Toolbar {filter} onFilter={changeFilter} counts={board.counts} />

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  {#if loading}
    <p class="empty">Cargando…</p>
  {:else if board.tasks.length === 0}
    <EmptyState {filter} />
  {:else}
    <ul class="task-list">
      {#each board.tasks as task (task.id)}
        <TaskItem {task} onToggle={toggleTask} onDelete={deleteTask} />
      {/each}
    </ul>
  {/if}
</main>