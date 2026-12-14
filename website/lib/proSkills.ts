// Public catalog only. The licensed files are delivered by the Pro MCP server.
export const proSkills = [
  {
    id: 'migration-review',
    title: 'Plan and review a migration',
    description: 'Choose a first module, check for missing inputs around business rules and prepare a printable report.',
  },
  {
    id: 'port-pitfalls',
    title: 'Check library behavior',
    description: 'Identify differences in rounding, sorting, string length and JSON output before choosing a Rust crate.',
  },
  {
    id: 'port-web-server',
    title: 'Move an HTTP service',
    description: 'Port one route at a time and check status codes, headers, query parameters and error responses.',
  },
  {
    id: 'port-database-layer',
    title: 'Migrate database access',
    description: 'Check how Rust handles nulls, numeric types, row ordering and transaction outcomes.',
  },
  {
    id: 'port-cli',
    title: 'Preserve a CLI contract',
    description: 'Keep help text, exit codes and output streams consistent for scripts that depend on them.',
  },
  {
    id: 'port-erp-reports',
    title: 'Reconcile invoice exports',
    description: 'Compare individual rows and CSV formatting to catch billing errors that cancel out in the grand total.',
  },
  {
    id: 'fix-diff-mismatches',
    title: 'Investigate failing cases',
    description: 'Group differences by cause, find a relevant porting recipe and rerun the cases that exposed the issue.',
  },
] as const
