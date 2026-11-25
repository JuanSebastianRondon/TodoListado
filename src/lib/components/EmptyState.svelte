<script lang="ts">
  import type { Filter } from "../types";

  let { filter }: { filter: Filter } = $props();

  const messages: Record<Filter, string> = {
    all: "Aún no hay tareas. Escribe la primera arriba.",
    active: "¡Todo al día! No tienes pendientes.",
    completed: "Todavía no has completado ninguna tarea.",
  };
</script>

<p class="empty">{messages[filter]}</p>

<style>
  .empty {
    margin: 0;
    padding: 2rem 1rem;
    text-align: center;
    opacity: 0.7;
  }
</style>