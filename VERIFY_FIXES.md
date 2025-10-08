# Verification Guide for Bug Fixes

## What Was Fixed

1. **`is_directory` field now correctly identifies directories**
   - Previously: Always `false` 
   - Now: `true` for directories (nodes with children), `false` for files

2. **Removed phantom root entry**
   - Previously: First row had empty/null name with inflated size
   - Now: Only actual filesystem entries are exported

## How to Verify

### Quick Test (Command Line)

```bash
# Generate a report
dua report -o test_report.arrow tests/fixtures/sample-01

# Expected output:
# - Should report ~11-12 entries (not 13 with phantom root)
# - No warning messages
```

### Detailed Verification (Python/Polars)

If you have Polars installed:

```python
import polars as pl

# Read the report
df = pl.read_ipc("test_report.arrow")

print(f"Total entries: {len(df)}")

# Check 1: No null or empty names
empty_names = df.filter((pl.col("name").is_null()) | (pl.col("name") == ""))
print(f"\n✓ Entries with null/empty names: {len(empty_names)} (should be 0)")

# Check 2: Directories are properly marked
dirs = df.filter(pl.col("is_directory"))
files = df.filter(~pl.col("is_directory"))

print(f"\n✓ Directories found: {len(dirs)}")
print("Directory names:")
for name in dirs["name"].to_list():
    print(f"  - {name}")

print(f"\n✓ Files found: {len(files)}")
print("File names (first 10):")
for name in files["name"].to_list()[:10]:
    print(f"  - {name}")

# Check 3: Sizes should be reasonable
total_size = df["size_bytes"].cast(pl.Float64).sum()
max_size = df["size_bytes"].cast(pl.Float64).max()

print(f"\n✓ Total size: {total_size / (1024**2):.2f} MB")
print(f"✓ Largest entry: {max_size / (1024**2):.2f} MB")

# Check 4: Directory structure makes sense
# Directories should generally have entry_count > 0 if they're not empty
non_empty_dirs = df.filter(
    pl.col("is_directory") & 
    pl.col("entry_count").is_not_null() &
    (pl.col("entry_count") > 0)
)
print(f"\n✓ Non-empty directories: {len(non_empty_dirs)}")
```

### Expected Results for sample-01

The `tests/fixtures/sample-01` directory contains:

**Directories (should have is_directory=true):**
- `dir` (top-level directory)
- `dir/empty-dir` 
- `dir/sub`

**Files (should have is_directory=false):**
- `a` (256 bytes)
- `b.empty` (0 bytes)
- `z123.b` (123 bytes)
- `.hidden.666` (666 bytes)
- `dir/1000bytes` (1000 bytes)
- `dir/dir-a.kb` (1024 bytes)
- `dir/dir-a.1mb` (~1MB)
- `dir/sub/dir-sub-a.256kb` (~256KB)

**Note:** Symlinks like `c.lnk` may or may not appear depending on how dua handles them.

Total expected entries: 11-13 (depending on symlink handling)

### Visual Inspection

```python
import polars as pl

df = pl.read_ipc("test_report.arrow")

# Show all entries with their type
display_df = df.select([
    "name",
    "is_directory", 
    (pl.col("size_bytes").cast(pl.Float64) / 1024).alias("size_kb"),
    "depth"
]).sort("depth", "name")

print(display_df)
```

Expected output should look like:

```
┌─────────────────────┬───────────────┬──────────┬───────┐
│ name                │ is_directory  │ size_kb  │ depth │
├─────────────────────┼───────────────┼──────────┼───────┤
│ tests/fixtures/...  │ true          │ 1234.56  │ 0     │
│ a                   │ false         │ 0.25     │ 1     │
│ dir                 │ true          │ 1000.23  │ 1     │
│ 1000bytes           │ false         │ 0.98     │ 2     │
│ empty-dir           │ true          │ 0.00     │ 2     │
│ sub                 │ true          │ 256.00   │ 2     │
└─────────────────────┴───────────────┴──────────┴───────┘
```

## Common Issues

### Issue: Still seeing phantom root
**Solution:** Make sure you rebuilt after the fix:
```bash
cargo build --release --features arrow-report
```

### Issue: Still seeing is_directory all false
**Solution:** Clear any cached builds and rebuild:
```bash
cargo clean
cargo build --release --features arrow-report
```

### Issue: Different entry count than expected
**Possible causes:**
- Hidden files (`.hidden.666` is included)
- Symlinks might be skipped or included based on options
- Empty directories are included

## Automated Test

You can also add a test to verify the fix:

```bash
#!/bin/bash

# Generate report
dua report -o /tmp/verify.arrow tests/fixtures/sample-01

# Check entry count (should be > 0 and < 20)
# This would require Python/Polars or another Arrow tool

echo "✓ Report generated successfully"
echo "  Please verify with Python/Polars script above"
```

## Summary

After the fixes:
- ✅ No phantom entries with null/empty names
- ✅ Directories correctly marked with `is_directory = true`
- ✅ Files correctly marked with `is_directory = false`
- ✅ Entry counts match filesystem structure
- ✅ Sizes are accurate and reasonable

If you encounter any issues, please check the build was done after applying the fixes, and that you're using the correct binary.

