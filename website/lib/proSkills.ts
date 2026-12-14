// Public catalog and results from synthetic examples. Licensed materials stay on the Pro MCP server.
export const skillGroups = [
  {
    id: 'review',
    title: 'Plan and review',
    skills: [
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
        id: 'fix-diff-mismatches',
        title: 'Investigate failing cases',
        description: 'Group differences by cause, find a relevant porting recipe and rerun the cases that exposed the issue.',
      },
    ],
  },
  {
    id: 'data',
    title: 'Services and data',
    skills: [
      {
        id: 'port-web-server',
        title: 'Move an HTTP service',
        description: 'Port one route at a time and check status codes, headers, query parameters and error responses.',
      },
      {
        id: 'port-partial-updates',
        title: 'Verify partial updates',
        description: 'Read the saved record after a PATCH request. Check what happens when a field is omitted, cleared or set to false.',
        example: 'Eight simulated responses returned 204 on both sides. Two records differed. Distinguishing a missing field from an explicit null restored all eight.',
        reference: 'https://docs.rs/serde_with/latest/serde_with/rust/double_option/',
        source: 'Serde field presence',
      },
      {
        id: 'port-database-layer',
        title: 'Migrate database access',
        description: 'Check how Rust handles nulls, numeric types, row ordering and transaction outcomes.',
      },
      {
        id: 'port-erp-reports',
        title: 'Reconcile invoice exports',
        description: 'Compare individual rows and CSV formatting to catch billing errors that cancel out in the grand total.',
      },
    ],
  },
  {
    id: 'interfaces',
    title: 'Packages and interfaces',
    skills: [
      {
        id: 'port-cli',
        title: 'Preserve a CLI contract',
        description: 'Keep help text, exit codes and output streams consistent for scripts that depend on them.',
      },
      {
        id: 'verify-native-install',
        title: 'Check the installed npm package',
        description: 'Inspect the platform dependency and binary. An optional load test checks which backend the installed package selects.',
        example: 'Two test calls gave the same answers on a Mac with and without the platform package installed. The second installation silently used JavaScript.',
        reference: 'https://github.com/npm/cli/issues/4828',
        source: 'npm platform dependency report',
      },
      {
        id: 'port-python-bindings',
        title: 'Preserve Python behavior',
        description: 'Check which calls a Rust extension accepts and whether changes to a shared list remain visible to Python callers.',
        example: 'Appending an item returned None in both versions. Only the Python version kept the change. Returning a shared list from Rust restored the expected behavior.',
        reference: 'https://github.com/PyO3/pyo3/discussions/3223',
        source: 'PyO3 discussion on copying',
      },
    ],
  },
  {
    id: 'runtime',
    title: 'Messages and streams',
    skills: [
      {
        id: 'port-protobuf-relay',
        title: 'Preserve newer Protobuf fields',
        description: 'Send a newer message through an older relay. Check what survives when the relay forwards or edits the message.',
        example: 'The first Rust relay preserved the selected fields in 2 of 8 cases. The fix passed all 8. Only 4 outputs matched the Python bytes exactly. Signed messages can require a separate byte check.',
        reference: 'https://protobuf.dev/programming-guides/proto3/#unknowns',
        source: 'Protobuf unknown fields',
      },
      {
        id: 'verify-stream-boundaries',
        title: 'Check streamed text',
        description: 'Split a byte stream at different positions to catch damaged UTF-8 characters and broken line endings.',
        example: 'Three different splits inside one emoji corrupted the text. Keeping incomplete bytes until the next read fixed all three. The repaired reader passed all 17 ways we split or delivered the input.',
        reference: 'https://github.com/actions/toolkit/issues/2554',
        source: 'GitHub Actions streaming report',
      },
      {
        id: 'port-async-writes',
        title: 'Resume interrupted writes',
        description: 'Interrupt a Tokio write at each byte boundary and check for dropped or duplicated bytes on the same stream.',
        example: 'We interrupted a five-byte write at each of four positions. Retrying from the beginning duplicated bytes every time. Sending only the remaining bytes passed all four.',
        reference: 'https://docs.rs/tokio/latest/tokio/io/trait.AsyncWriteExt.html#method.write_all',
        source: 'Tokio cancellation behavior',
      },
      {
        id: 'verify-json-ids',
        title: 'Keep large JSON IDs distinct',
        description: 'Follow identifiers from a Rust response through JavaScript parsing. Check for lost digits, type changes and collisions.',
        example: 'Rust sent three consecutive integers starting at 9,007,199,254,740,991. JavaScript read only two distinct values. When both sides agreed to use decimal strings, all three IDs survived.',
        reference: 'https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER',
        source: 'JavaScript safe integers',
      },
    ],
  },
  {
    id: 'recovery',
    title: 'Jobs and recovery',
    skills: [
      {
        id: 'verify-job-retries',
        title: 'Catch duplicate job effects',
        description: 'Replay interrupted jobs in a test environment. Check what a retry did to the recipient, even when the job finished successfully.',
        example: 'Eight jobs finished successfully, but a simulated notification service recorded ten deliveries. Reusing a stable key for each job let the service discard the two duplicates.',
        reference: 'https://docs.bullmq.io/patterns/idempotent-jobs',
        source: 'BullMQ retry guidance',
      },
      {
        id: 'verify-kafka-recovery',
        title: 'Check Kafka restart safety',
        description: 'Compare committed offsets with completed work in each partition. Find messages a consumer could skip after a crash.',
        example: 'Message 11 finished before message 10. Committing offset 12 at that point would skip message 10 on restart. Waiting until both writes were durable closed the gap in the trace.',
        reference: 'https://docs.rs/rdkafka/latest/rdkafka/consumer/trait.Consumer.html#tymethod.commit',
        source: 'Rust Kafka consumer commits',
      },
      {
        id: 'port-daily-schedules',
        title: 'Keep daily jobs on local time',
        description: 'Compare a full year of planned runs, including dates when a local time occurs twice or disappears.',
        example: 'A 9 a.m. New York job ran an hour off on two dates in our 2026 simulation. Using calendar days instead of 24-hour intervals matched all 365 dates.',
        reference: 'https://docs.rs/chrono/latest/chrono/struct.Days.html',
        source: 'Chrono calendar arithmetic',
      },
    ],
  },
]

export const proSkills = skillGroups.flatMap(group => group.skills)
