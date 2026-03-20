# fs-cleanup Implementation

## Public API

```rust
pub fn find_duplicates(path: &Path, opts: DupeOptions, progress: impl FnMut(DupeProgress)) -> Result<Vec<DuplicateGroup>>
pub fn recommend(path: &Path) -> Result<Vec<Recommendation>>
pub fn format_size(bytes: u64) -> String
```

### Types
- `DupeOptions { min_size: u64, max_depth: Option<usize>, exclude_patterns: Vec<String> }`
- `DupeProgress { phase: String, processed: u64, total: u64 }`
- `DuplicateGroup { hash: String, file_size: u64, paths: Vec<PathBuf>, wasted_bytes: u64 }`
- `Recommendation { path: PathBuf, reason: String, size: u64, kind: RecommendationKind }`
- `RecommendationKind { LargeFile, OldFile, CacheDir }`
- `CleanupError { PathNotFound, Io }`

## CLI Command

```
# Find duplicate files
$ fs dupes ~/Documents
Group 1 — 4.2 MB each, 4.2 MB wasted (2 files)
  /Users/me/Documents/photo.jpg
  /Users/me/Documents/backup/photo.jpg

1 duplicate groups, 4.2 MB total wasted

# Show cleanup recommendations
$ fs clean ~/Projects
Cache/build directories:
     1.2 GB  /Users/me/Projects/app/node_modules
   345.0 MB  /Users/me/Projects/rust-app/target

Large files (>100 MB):
   512.0 MB  /Users/me/Projects/data.bin

Total potential savings: 2.1 GB
```

## Tests

- `test_detect_duplicates` — creates 3 identical files + 1 unique file in a temp dir, verifies exactly 1 duplicate group with 3 members and correct wasted_bytes
- `test_min_size_filter` — creates small duplicate files, sets min_size above their size, verifies they are filtered out

## Status
DONE
