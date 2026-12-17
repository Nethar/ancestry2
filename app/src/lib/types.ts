export type Sex = "Male" | "Female" | "Unknown";

export interface PersonSummary {
  id: number;
  given: string;
  surname: string;
  birth_surname: string;
  sex: Sex;
  living: boolean;
  birth: string | null;
  death: string | null;
}

export interface TreeStats {
  people: number;
  families: number;
  events: number;
  media: number;
  groups: number;
}

export interface ImportReport {
  format: string;
  saved_by: string;
  people: number;
  families: number;
  events: number;
  media: number;
  groups: number;
  warnings: string[];
}

export interface TreeOverview {
  name: string;
  path: string | null;
  unsaved_import: boolean;
  stats: TreeStats;
  report: ImportReport | null;
  people: PersonSummary[];
  active_person: number | null;
}

export interface UiError {
  code: "password_required" | "wrong_password" | "error";
  message: string;
}

export interface AppInfo {
  app_version: string;
  core_version: string;
  file_extension: string;
}
