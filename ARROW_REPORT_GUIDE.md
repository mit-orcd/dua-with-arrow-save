# Apache Arrow Report Feature

This guide explains how to use the new `report` command in dua-cli to generate structured reports of your disk usage analysis.

## Overview

The `report` command allows you to export all filesystem metadata gathered during a disk usage scan into Apache Arrow format. This enables powerful data analysis using tools like Polars, Pandas, or any other tool that supports Apache Arrow.

## Features

- **Apache Arrow IPC Format**: Fast, columnar storage format (also known as Feather v2)
- **Parquet Support**: Optional Parquet format with compression
- **Complete Metadata**: Captures all file/directory information including:
  - Full paths
  - File sizes (supports values up to 128-bit integers via Decimal128)
  - Modification times
  - Directory entry counts
  - Error flags
  - Tree depth information

## Installation

The report feature is enabled by default. To build without it:

```bash
cargo build --no-default-features --features tui-crossplatform
```

## Usage

### Basic Usage

Generate a report for the current directory:

```bash
dua report -o report.arrow
```

### Analyze a Specific Directory

```bash
dua report -o /tmp/my_disk_report.arrow /path/to/analyze
```

### Generate Parquet Format

```bash
dua report -o report.parquet -F parquet /path/to/analyze
```

Or let dua infer the format from the file extension:

```bash
dua report -o report.parquet /path/to/analyze  # Automatically uses Parquet
dua report -o report.arrow /path/to/analyze     # Automatically uses Arrow
```

### Command Options

```
Usage: dua report [OPTIONS] --output <OUTPUT> [INPUT]...

Options:
  -o, --output <OUTPUT>    Path to the output file (.arrow, .ipc, or .parquet)
  -F, --format <FORMAT>    Output format (arrow or parquet)
  -t, --threads <THREADS>  Number of threads to use (default: auto)
  -A, --apparent-size      Display apparent size instead of disk usage
  -l, --count-hard-links   Count hard-linked files multiple times
  -x, --stay-on-filesystem Don't cross filesystem boundaries
  -i, --ignore-dirs <DIRS> Directories to ignore during traversal
  -h, --help              Print help
```

## Data Schema

The generated report contains the following columns:

| Column | Type | Description |
|--------|------|-------------|
| `path` | String | Full path to the file/directory |
| `parent_path` | String | Path to the parent directory (nullable) |
| `name` | String | Name of the file/directory |
| `size_bytes` | Decimal128 | Size in bytes (precision 38, scale 0) |
| `mtime_ms` | Timestamp | Modification time in milliseconds since Unix epoch |
| `entry_count` | UInt64 | Number of entries (for directories, nullable) |
| `is_directory` | Boolean | Whether this is a directory |
| `metadata_io_error` | Boolean | Whether there was an error reading metadata |
| `depth` | UInt64 | Depth in the directory tree |

## Analyzing Reports with Polars (Python)

### Installation

```bash
pip install polars pyarrow matplotlib
```

### Basic Analysis

```python
import polars as pl

# Read the report
df = pl.read_ipc("disk_usage_report.arrow")

# Convert size to more readable units
df = df.with_columns([
    pl.col("size_bytes").cast(pl.Float64).alias("size_bytes_float"),
    (pl.col("size_bytes").cast(pl.Float64) / (1024 ** 3)).alias("size_gb"),
])

# Find largest files
largest = df.filter(
    ~pl.col("is_directory")
).sort("size_bytes_float", descending=True).head(20)

print(largest)
```

### Advanced Analysis Examples

See the complete Jupyter notebook in `examples/analyze_dua_report.ipynb` for:

- Finding largest files and directories
- Analyzing file age distribution
- Visualizing directory size distribution
- Identifying cleanup candidates (old large files)
- Tracking disk usage growth over time
- Custom filtering and reporting

## Use Cases

### 1. Periodic Disk Usage Monitoring

Generate reports regularly and compare them to track growth:

```bash
# Weekly report
dua report -o reports/disk_$(date +%Y%m%d).arrow /data

# Analyze trends in Python
import polars as pl
import glob

reports = sorted(glob.glob("reports/*.arrow"))
dfs = [pl.read_ipc(f).with_columns(pl.lit(f).alias("report_date")) for f in reports]
all_data = pl.concat(dfs)
```

### 2. Finding Space Hogs

Quickly identify what's consuming the most space:

```python
df = pl.read_ipc("report.arrow")

# Top 10 directories
top_dirs = df.filter(
    pl.col("is_directory")
).sort("size_bytes", descending=True).head(10)
```

### 3. Compliance and Auditing

Export filtered data for compliance reviews:

```python
# Find files larger than 1GB
large_files = df.filter(
    (~pl.col("is_directory")) & 
    (pl.col("size_bytes") > 1024**3)
).select(["path", "size_bytes", "mtime_ms"])

# Export to CSV for review
large_files.write_csv("large_files_audit.csv")
```

### 4. Cleanup Planning

Identify old, unused files:

```python
from datetime import datetime, timedelta

# Files not modified in 2 years
old_date = datetime.now() - timedelta(days=730)
old_files = df.filter(
    (~pl.col("is_directory")) &
    (pl.from_epoch(pl.col("mtime_ms"), time_unit="ms") < old_date)
)
```

## Performance Tips

1. **Use Parquet for long-term storage**: Parquet files are compressed and more efficient for storage
2. **Use Arrow for fast analysis**: Arrow IPC format is faster to read/write
3. **Thread count**: Adjust `-t` for optimal performance on your system
4. **Ignore directories**: Use `-i` to skip large system directories you don't need to analyze

## Comparing with Other Tools

### vs. `du` with post-processing

❌ **Traditional approach**:
```bash
du -a /path | awk '{print $2","$1}' > output.csv
# Limited metadata, slow for large directories, text parsing overhead
```

✅ **dua report**:
```bash
dua report -o output.arrow /path
# Complete metadata, parallel scanning, efficient binary format
```

### vs. `ncdu` export

`ncdu` can export JSON, but:
- JSON is text-based and larger
- Slower to parse for analysis
- Limited query capabilities

Arrow/Parquet formats:
- Binary and compact
- Native support in data analysis tools
- Columnar format optimized for analytics

## Integration with Data Analysis Stacks

The Apache Arrow format is supported by many tools:

- **Python**: Polars, Pandas, PyArrow, Dask
- **R**: arrow package
- **Julia**: Arrow.jl
- **Rust**: arrow crate
- **JavaScript**: apache-arrow npm package
- **Databases**: DuckDB, ClickHouse, many others

Example with DuckDB:

```sql
-- Query the report directly with SQL
SELECT 
    name,
    size_bytes / (1024*1024*1024) as size_gb
FROM 'disk_usage_report.arrow'
WHERE is_directory = false
ORDER BY size_bytes DESC
LIMIT 10;
```

## Troubleshooting

### Large File Sizes

If your report files are very large, consider:

1. Using Parquet format for better compression
2. Filtering paths during generation (only scan specific directories)
3. Using the `--ignore-dirs` option to skip unnecessary directories

### Memory Usage

For very large filesystems (millions of files):

- The report generation uses streaming and shouldn't spike memory
- The resulting file can be read in chunks with Polars using `scan_ipc()` instead of `read_ipc()`

### Permission Errors

Files/directories you can't read will be marked with `metadata_io_error = true`. Check the error count in the statistics:

```python
error_count = df.filter(pl.col("metadata_io_error")).height
print(f"Entries with errors: {error_count}")
```

## Future Enhancements

Potential future additions:
- Incremental reports (only changed files)
- File content hashing for duplicate detection
- Extended attributes and ACL information
- Custom metadata fields

## Contributing

Found a bug or have a feature request? Please open an issue on GitHub!

## License

This feature is part of dua-cli and is licensed under the MIT License.


