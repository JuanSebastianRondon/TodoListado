<script lang="ts">
    import type { Task} from "../types";
    type Props = {
        task: Task;
        onToggle: (id: number) => void;
        onDelete: (id: number) => void;  
    };

    let { task, onToggle, onDelete } : Props= $props();
</script>

<li class:completed={task.completed}>
    <input
        type="checkbox"
        checked={task.completed}
        onchange={() => onToggle(task.id)}
        aria-label={task.completed ? "Marcar como incompleta" : "Marcar como completa"}
    />

    <span>{task.title}</span>
    <button
        class="delete"
        onclick={() => onDelete(task.id)}
        aria-label="Eliminar {task.title}"
        title="Eliminar {task.title}"
    >
    x
    </button>
</li>

<style>
  li {
    display: flex;
    gap: 0.75rem;
    align-items: center;
    padding: 0.75rem 1rem;
    background: var(--surface);
    border-radius: var(--radius);
    box-shadow: var(--shadow-sm);
  }

  li.completed span {
    text-decoration: line-through;
    color: var(--text-muted);
  }

  input[type="checkbox"] {
    margin: 0;
    accent-color: var(--accent);
  }

  span {
    flex: 1;
    overflow-wrap: anywhere;
  }

  .delete {
    border: 0;
    background: transparent;
    color: var(--danger);
    font-size: 1.1rem;
    line-height: 1;
    cursor: pointer;
    padding: 0.35rem 0.6rem;
    border-radius: 6px;
  }

  .delete:hover {
    background: var(--danger-bg);
  }
</style>