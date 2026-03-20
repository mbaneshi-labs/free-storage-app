# fs-procs Implementation

## Public API
- `fs_procs::list(opts: &ListOptions) -> Result<Vec<ProcessInfo>, Error>` -- main entry point, lists all processes filtered and sorted
- `fs_procs::build_tree(procs: &[ProcessInfo]) -> Vec<TreeNode>` -- builds parent-child tree from flat process list
- `fs_procs::format_memory(bytes: u64) -> String` -- human-readable memory formatting
- `fs_procs::filter::apply(procs: &[ProcessInfo], filter: &ProcessFilter) -> Vec<ProcessInfo>` -- filter by name, user, min CPU/memory
- `fs_procs::filter::sort(procs: &mut [ProcessInfo], field: SortField)` -- sort by cpu, mem, pid, or name
- `fs_procs::tree::build(procs: &[ProcessInfo]) -> Vec<TreeNode>` -- build tree hierarchy
- `fs_procs::tree::format_tree(roots: &[TreeNode]) -> Vec<(String, &ProcessInfo)>` -- format tree with box-drawing prefixes

## CLI Command
```
# Default: list all processes sorted by CPU
fs ps

# Sort by memory
fs ps --sort mem

# Sort by PID
fs ps --sort pid

# Show process tree
fs ps --tree

# Output columns: PID, USER, CPU%, MEM, NAME, COMMAND
```

## Tests
- `current_process_appears_in_list` -- verifies the test's own PID is in the process list
- `filter_by_name` -- verifies filtering by a nonexistent name yields empty results
- `sort_by_pid` -- verifies PID sort produces ascending order
- `tree_builds_without_panic` -- verifies tree construction returns at least one root
- `format_memory_works` -- verifies byte formatting for B, K, M, G ranges

## Status
DONE
