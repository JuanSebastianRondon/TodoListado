export type Task = {
  id: number;
  title: string;
  completed: boolean;
  createdAt: string;
  updatedAt: string;
};

export type Filter = "all" | "active" | "completed";

export type Counts= {
  total: number;
  pending: number;
  completed: number;
};

export type Board = {
  tasks: Task[];
  counts: Counts;
};