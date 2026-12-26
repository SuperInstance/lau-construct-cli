# Changelog

## 0.2.0

- `ConstructDebug` no longer returns an invented three-step trace or an always-passing report. It returns what you record with `record_step` and `record_flow`; with nothing recorded the report is UNKNOWN.
- Control characters in names and text are shown as spaces.
- `deploy_room` refuses negative or non-finite dimensions and non-finite gravity; `deployed_at` is the time in Unix seconds, not "now".
- `list_deployments` is ordered by room id.
- The progress bar is full when something was spent from an empty budget.
