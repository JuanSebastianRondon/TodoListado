import { invoke } from "@tauri-apps/api/core";
import type { Board, Filter } from "../types";

export const listTasks = (filter: Filter) =>
  invoke<Board>("list_tasks", { filter });

export const createTask = (title: string) =>
  invoke<number>("create_task", { title });

export const setTaskCompleted = (id: number, completed: boolean) =>
  invoke<void>("set_task_completed", { id, completed });

export const deleteTask = (id: number) =>
  invoke<void>("delete_task", { id });