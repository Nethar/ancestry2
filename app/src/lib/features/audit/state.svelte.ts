// Poslední výsledek kontroly: po přechodu na osobu a novém otevření okna zůstane.
import type { TreeIssue } from "../search/api";

export const lastCheck = $state({
  issues: null as TreeIssue[] | null,
  version: -1,
  kind: "" as TreeIssue["kind"] | "",
});
