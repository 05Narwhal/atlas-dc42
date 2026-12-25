## Opening an image

A DiskCopy 4.2 image is an 84-byte header, the disk's data, then optional *tag* bytes. It is the floppy image format of classic Mac OS.

[`open`] takes a path and returns the disk data as a [`BlockSource`](atlas_fs_core::io::block::BlockSource). [`open_source`] takes any `BlockSource` and also returns the [`Header`].

```rust,no_run
use std::path::Path;
use std::sync::Arc;

use atlas_fs_core::io::block::BlockSource;
use atlas_fs_core::io::file::FileSource;

# fn main() -> Result<(), atlas_fs_core::error::Error> {
let file = Arc::new(FileSource::open(Path::new("floppy.dc42"))?);
let (header, disk) = atlas_dc42::open_source(file)?;
println!("{}", String::from_utf8_lossy(&header.name));
println!("{} bytes of disk", disk.len());
# Ok(())
# }
```

The disk usually holds an HFS or FAT volume. Read it with `atlas-hfs` or `atlas-fat`.

The disk name is Mac OS Roman, not UTF-8. The example above is only right for plain ASCII names.

### What is refused

Opening fails with a `Corrupt` error when:

- the two bytes at offset 82 are not `01 00`;
- the name is longer than 63 bytes;
- the data size is zero or not a multiple of 512;
- the header, data and tags do not fit inside the file.

Other disk image formats, including the newer DiskCopy 6 (NDIF) images, are not read by this crate.

## Checksums and limits

The data checksum in the header is **not** checked when opening, so a damaged floppy image still opens. [`checksum`] computes the format's checksum, so a program can compare and report.

```rust,no_run
use std::path::Path;
use std::sync::Arc;

use atlas_fs_core::io::block::BlockSource;
use atlas_fs_core::io::file::FileSource;

# fn main() -> Result<(), atlas_fs_core::error::Error> {
let file = Arc::new(FileSource::open(Path::new("floppy.dc42"))?);
let (header, disk) = atlas_dc42::open_source(file)?;
let sum = atlas_dc42::checksum(&disk, 0, disk.len())?;
println!("data intact: {}", sum == header.data_checksum);
# Ok(())
# }
```

- **Read only.** Nothing in this crate writes to an image.
- **Tag bytes** are not part of the disk and are not exposed. Their stored checksum is in [`Header::tag_checksum`].
- **No `unsafe`.** Every size in the header is checked against the file before use.
- **Fuzzed.** A `cargo-fuzz` target in `fuzz/` runs the parser on arbitrary bytes.

[`CAPABILITIES`] is the same information as data.
