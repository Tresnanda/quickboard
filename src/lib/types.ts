// Backend item model (mirrors crates/quickboard-core/src/model.rs — do not
// drift). `category`/`environment` are the names of the rows the ids point at.
export type Kind = "Text" | "File";

export type Item = {
  id: string;
  label: string;
  kind: Kind;
  category: string;
  category_id?: string;
  confidential: boolean;
  pinned: boolean;
  created_at: number;
  updated_at: number;
  last_used_at: number;
  use_count: number;
  environment: string;
  environment_id?: string;
  mime?: string | null; // File items only — the stored mime (e.g. "image/png"); null for text/confidential
};

// Rich content type used by the UI (tabs / card rendering). An explicit one is
// core appearance data; otherwise it is derived. See lib/content-type.ts.
export type ContentType = "note" | "link" | "image" | "file" | "code";
