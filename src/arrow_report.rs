use anyhow::{Context, Result};
use arrow::array::{
    ArrayRef, BooleanBuilder, Decimal128Builder, StringBuilder, TimestampMillisecondBuilder,
    UInt64Builder,
};
use arrow::datatypes::{DataType, Field, Schema, TimeUnit};
use arrow::ipc::writer::FileWriter;
use arrow::record_batch::RecordBatch;
use petgraph::Direction;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use crate::traverse::{Tree, TreeIndex};
use crate::{get_entry_or_panic, WalkOptions};

/// Export the traversal tree to Apache Arrow format
pub fn export_to_arrow(
    tree: &Tree,
    root_index: TreeIndex,
    output_path: &Path,
    _walk_options: &WalkOptions,
) -> Result<()> {
    // Define the schema for our Arrow file
    // Using Decimal128 for size_bytes to support u128 values (precision 38, scale 0)
    let schema = Schema::new(vec![
        Field::new("path", DataType::Utf8, false),
        Field::new("parent_path", DataType::Utf8, true),
        Field::new("name", DataType::Utf8, false),
        Field::new("size_bytes", DataType::Decimal128(38, 0), false),
        Field::new("mtime_ms", DataType::Timestamp(TimeUnit::Millisecond, None), true),
        Field::new("entry_count", DataType::UInt64, true),
        Field::new("is_directory", DataType::Boolean, false),
        Field::new("metadata_io_error", DataType::Boolean, false),
        Field::new("depth", DataType::UInt64, false),
    ]);

    // Create builders for each column
    let mut path_builder = StringBuilder::new();
    let mut parent_path_builder = StringBuilder::new();
    let mut name_builder = StringBuilder::new();
    let mut size_builder = Decimal128Builder::new().with_precision_and_scale(38, 0).unwrap();
    let mut mtime_builder = TimestampMillisecondBuilder::new();
    let mut entry_count_builder = UInt64Builder::new();
    let mut is_directory_builder = BooleanBuilder::new();
    let mut metadata_io_error_builder = BooleanBuilder::new();
    let mut depth_builder = UInt64Builder::new();

    // Traverse the tree and collect data
    // Skip the root node itself (it's a virtual node) and only process its children
    for child_index in tree.neighbors_directed(root_index, Direction::Outgoing) {
        collect_tree_data(
            tree,
            child_index,
            String::new(),
            0,
            &mut path_builder,
            &mut parent_path_builder,
            &mut name_builder,
            &mut size_builder,
            &mut mtime_builder,
            &mut entry_count_builder,
            &mut is_directory_builder,
            &mut metadata_io_error_builder,
            &mut depth_builder,
        );
    }

    // Build the arrays
    let path_array = Arc::new(path_builder.finish()) as ArrayRef;
    let parent_path_array = Arc::new(parent_path_builder.finish()) as ArrayRef;
    let name_array = Arc::new(name_builder.finish()) as ArrayRef;
    let size_array = Arc::new(size_builder.finish()) as ArrayRef;
    let mtime_array = Arc::new(mtime_builder.finish()) as ArrayRef;
    let entry_count_array = Arc::new(entry_count_builder.finish()) as ArrayRef;
    let is_directory_array = Arc::new(is_directory_builder.finish()) as ArrayRef;
    let metadata_io_error_array = Arc::new(metadata_io_error_builder.finish()) as ArrayRef;
    let depth_array = Arc::new(depth_builder.finish()) as ArrayRef;

    // Create a record batch
    let batch = RecordBatch::try_new(
        Arc::new(schema.clone()),
        vec![
            path_array,
            parent_path_array,
            name_array,
            size_array,
            mtime_array,
            entry_count_array,
            is_directory_array,
            metadata_io_error_array,
            depth_array,
        ],
    )
    .context("Failed to create Arrow RecordBatch")?;

    // Write to Arrow IPC file (Feather v2 format)
    let file = File::create(output_path)
        .context(format!("Failed to create output file: {:?}", output_path))?;
    let mut writer = FileWriter::try_new(file, &schema)
        .context("Failed to create Arrow FileWriter")?;
    
    writer.write(&batch)
        .context("Failed to write RecordBatch")?;
    
    writer.finish()
        .context("Failed to finalize Arrow file")?;

    Ok(())
}

/// Recursively collect tree data into Arrow builders
#[allow(clippy::too_many_arguments)]
fn collect_tree_data(
    tree: &Tree,
    node_index: TreeIndex,
    parent_path: String,
    depth: u64,
    path_builder: &mut StringBuilder,
    parent_path_builder: &mut StringBuilder,
    name_builder: &mut StringBuilder,
    size_builder: &mut Decimal128Builder,
    mtime_builder: &mut TimestampMillisecondBuilder,
    entry_count_builder: &mut UInt64Builder,
    is_directory_builder: &mut BooleanBuilder,
    metadata_io_error_builder: &mut BooleanBuilder,
    depth_builder: &mut UInt64Builder,
) {
    let entry = get_entry_or_panic(tree, node_index);
    
    // Build the full path
    let name_str = entry.name.to_string_lossy().to_string();
    let current_path = if parent_path.is_empty() {
        name_str.clone()
    } else if name_str.is_empty() {
        parent_path.clone()
    } else {
        format!("{}/{}", parent_path, name_str)
    };

    // Add data to builders
    path_builder.append_value(&current_path);
    
    if parent_path.is_empty() {
        parent_path_builder.append_null();
    } else {
        parent_path_builder.append_value(&parent_path);
    }
    
    name_builder.append_value(&name_str);
    // Convert u128 to i128 (safe for file sizes as they won't exceed i128::MAX)
    size_builder.append_value(entry.size as i128);
    
    // Convert SystemTime to milliseconds since epoch
    match entry.mtime.duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            mtime_builder.append_value(duration.as_millis() as i64);
        }
        Err(_) => {
            mtime_builder.append_null();
        }
    }
    
    if let Some(count) = entry.entry_count {
        entry_count_builder.append_value(count);
    } else {
        entry_count_builder.append_null();
    }
    
    // Determine if this is a directory by checking if it has children
    let has_children = tree.neighbors_directed(node_index, Direction::Outgoing).count() > 0;
    is_directory_builder.append_value(has_children);
    metadata_io_error_builder.append_value(entry.metadata_io_error);
    depth_builder.append_value(depth);

    // Recursively process children
    let children: Vec<_> = tree
        .neighbors_directed(node_index, Direction::Outgoing)
        .collect();
    
    for child_index in children {
        collect_tree_data(
            tree,
            child_index,
            current_path.clone(),
            depth + 1,
            path_builder,
            parent_path_builder,
            name_builder,
            size_builder,
            mtime_builder,
            entry_count_builder,
            is_directory_builder,
            metadata_io_error_builder,
            depth_builder,
        );
    }
}

#[cfg(feature = "parquet")]
pub fn export_to_parquet(
    tree: &Tree,
    root_index: TreeIndex,
    output_path: &Path,
    _walk_options: &WalkOptions,
) -> Result<()> {
    use arrow::datatypes::SchemaRef;
    use parquet::arrow::ArrowWriter;
    use parquet::basic::Compression;
    use parquet::file::properties::WriterProperties;

    // Define the schema (same as Arrow export)
    // Using Decimal128 for size_bytes to support u128 values (precision 38, scale 0)
    let schema = Schema::new(vec![
        Field::new("path", DataType::Utf8, false),
        Field::new("parent_path", DataType::Utf8, true),
        Field::new("name", DataType::Utf8, false),
        Field::new("size_bytes", DataType::Decimal128(38, 0), false),
        Field::new("mtime_ms", DataType::Timestamp(TimeUnit::Millisecond, None), true),
        Field::new("entry_count", DataType::UInt64, true),
        Field::new("is_directory", DataType::Boolean, false),
        Field::new("metadata_io_error", DataType::Boolean, false),
        Field::new("depth", DataType::UInt64, false),
    ]);

    // Create builders for each column
    let mut path_builder = StringBuilder::new();
    let mut parent_path_builder = StringBuilder::new();
    let mut name_builder = StringBuilder::new();
    let mut size_builder = Decimal128Builder::new().with_precision_and_scale(38, 0).unwrap();
    let mut mtime_builder = TimestampMillisecondBuilder::new();
    let mut entry_count_builder = UInt64Builder::new();
    let mut is_directory_builder = BooleanBuilder::new();
    let mut metadata_io_error_builder = BooleanBuilder::new();
    let mut depth_builder = UInt64Builder::new();

    // Traverse the tree and collect data
    // Skip the root node itself (it's a virtual node) and only process its children
    for child_index in tree.neighbors_directed(root_index, Direction::Outgoing) {
        collect_tree_data(
            tree,
            child_index,
            String::new(),
            0,
            &mut path_builder,
            &mut parent_path_builder,
            &mut name_builder,
            &mut size_builder,
            &mut mtime_builder,
            &mut entry_count_builder,
            &mut is_directory_builder,
            &mut metadata_io_error_builder,
            &mut depth_builder,
        );
    }

    // Build the arrays
    let path_array = Arc::new(path_builder.finish()) as ArrayRef;
    let parent_path_array = Arc::new(parent_path_builder.finish()) as ArrayRef;
    let name_array = Arc::new(name_builder.finish()) as ArrayRef;
    let size_array = Arc::new(size_builder.finish()) as ArrayRef;
    let mtime_array = Arc::new(mtime_builder.finish()) as ArrayRef;
    let entry_count_array = Arc::new(entry_count_builder.finish()) as ArrayRef;
    let is_directory_array = Arc::new(is_directory_builder.finish()) as ArrayRef;
    let metadata_io_error_array = Arc::new(metadata_io_error_builder.finish()) as ArrayRef;
    let depth_array = Arc::new(depth_builder.finish()) as ArrayRef;

    // Create a record batch
    let batch = RecordBatch::try_new(
        Arc::new(schema.clone()),
        vec![
            path_array,
            parent_path_array,
            name_array,
            size_array,
            mtime_array,
            entry_count_array,
            is_directory_array,
            metadata_io_error_array,
            depth_array,
        ],
    )
    .context("Failed to create Arrow RecordBatch")?;

    // Create Parquet writer with compression
    let file = File::create(output_path)
        .context(format!("Failed to create output file: {:?}", output_path))?;
    
    let props = WriterProperties::builder()
        .set_compression(Compression::SNAPPY)
        .build();
    
    let mut writer = ArrowWriter::try_new(file, Arc::new(schema) as SchemaRef, Some(props))
        .context("Failed to create Parquet writer")?;
    
    writer.write(&batch)
        .context("Failed to write RecordBatch to Parquet")?;
    
    writer.close()
        .context("Failed to finalize Parquet file")?;

    Ok(())
}

