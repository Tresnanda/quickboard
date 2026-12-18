// Environments and Categories, owned by core as rows with ids (names are
// encrypted there). The UI still speaks names; this cache maps them to ids.
// Environments come in sidebar order; empty ones persist until deleted.

import { coreStore } from "./core-store";
import { listCategories, listEnvironments, type Category, type Environment } from "./ipc";

export type Taxonomy = { environments: Environment[]; categories: Category[] };

export const taxonomyStore = coreStore<Taxonomy>(
  { environments: [], categories: [] },
  async () => {
    const [environments, categories] = await Promise.all([listEnvironments(), listCategories()]);
    return { environments, categories };
  },
  ["taxonomy"],
);

export function useTaxonomy(): Taxonomy {
  return taxonomyStore.use();
}

export function environmentId(name: string): string | undefined {
  return taxonomyStore.get().environments.find((e) => e.name === name)?.id;
}

/** The ids of the Categories called `name`: in `environment` (a name), or in
 * every Environment when it is null (the "All environments" view, where one
 * folder card stands for all of them). */
export function categoryIds(name: string, environment: string | null): string[] {
  const { environments, categories } = taxonomyStore.get();
  const envId = environment === null ? null : environments.find((e) => e.name === environment)?.id;
  if (environment !== null && !envId) return [];
  return categories.filter((c) => c.name === name && (envId === null || c.environment_id === envId)).map((c) => c.id);
}
