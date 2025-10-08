# Bug Fixes for Arrow Report Feature

## Issues Identified

User reported two problems with the Arrow report output:

1. **`is_directory` always false**: All entries showed `is_directory = false` even for directories
2. **Phantom root entry**: First row had null/empty name and size approximately 2x the total directory size

## Root Causes

### Issue 1: is_directory Field

The `is_dir` field in `EntryData` is only set to `true` in one specific case - when a duplicate hard link is encountered (line 308-310 in traverse.rs). This is a very narrow case and doesn't represent regular directories.

```rust
// Only case where is_dir is set to true:
} else {
    data.entry_count = Some(0);
    data.is_dir = true;  // Only for duplicate inodes
}
```

For regular directories, `is_dir` remains `false` (the default value).

### Issue 2: Virtual Root Node

The traversal tree includes a virtual root node created in `Traversal::new()`:

```rust
pub fn new() -> Self {
    let mut tree = Tree::new();
    let root_index = tree.add_node(EntryData::default());  // Virtual root with defaults
    Self { tree, root_index }
}
```

This root node has:
- Empty name (PathBuf::default())
- is_dir = false (default)
- Size equal to the computed total of all children

The original export code was including this virtual root in the output, causing the phantom entry.

## Solutions Implemented

### Fix 1: Proper Directory Detection

Instead of relying on the `is_dir` field, we now determine if an entry is a directory by checking if it has children in the tree graph:

```rust
// Determine if this is a directory by checking if it has children
let has_children = tree.neighbors_directed(node_index, Direction::Outgoing).count() > 0;
is_directory_builder.append_value(has_children);
```

This correctly identifies:
- Directories: Have one or more child nodes
- Files: Have no child nodes

### Fix 2: Skip Virtual Root

Modified the export functions to skip the virtual root node and only export its children:

```rust
// Skip the root node itself (it's a virtual node) and only process its children
for child_index in tree.neighbors_directed(root_index, Direction::Outgoing) {
    collect_tree_data(
        tree,
        child_index,
        String::new(),
        0,
        // ... builders ...
    );
}
```

This ensures:
- Only actual filesystem entries are exported
- No phantom entries with null/empty names
- Correct entry count in the output

## Files Modified

- `src/arrow_report.rs`:
  - Modified `export_to_arrow()` to skip virtual root
  - Modified `export_to_parquet()` to skip virtual root
  - Modified `collect_tree_data()` to detect directories by checking for children

## Testing

After the fix, the report should now:
- ✅ Correctly identify directories vs files
- ✅ Have no phantom root entry
- ✅ Show accurate entry counts
- ✅ Properly set `is_directory` field based on node structure

## Example Output (Expected)

Before fix:
```
name: "", is_directory: false, size: 20000000  # Phantom root
name: "dir1", is_directory: false, size: 5000  # Wrong!
name: "file.txt", is_directory: false, size: 100
```

After fix:
```
name: "dir1", is_directory: true, size: 5000   # Correct!
name: "file.txt", is_directory: false, size: 100
```

## Verification

To verify the fixes work:

1. Generate a report:
   ```bash
   dua report -o test.arrow /path/to/directory
   ```

2. Check in Python/Polars:
   ```python
   import polars as pl
   df = pl.read_ipc("test.arrow")
   
   # Should have no null/empty names
   print(df.filter(pl.col("name") == ""))
   
   # Should have directories marked correctly
   print(df.filter(pl.col("is_directory")))
   ```

## Related Code References

- `src/traverse.rs`: EntryData structure and tree building
- `src/interactive/app/common.rs`: Shows how directories are detected in the TUI (line 119)
- `src/arrow_report.rs`: Export implementation

## Future Considerations

The `is_dir` field in `EntryData` might be underutilized. Consider:
- Setting it properly during traversal for all directories
- Or documenting that it's only set for duplicate hard links
- Or deprecating it in favor of tree structure checks

