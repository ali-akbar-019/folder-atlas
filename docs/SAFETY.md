# Safety

- Scanning never changes files. Symbolic links are not followed, and no administrator rights are requested.
- Files are only moved to the system trash after the user selects them and confirms. Nothing is permanently deleted.
- The backend rebuilds every path from the scan, re-checks the file (still a regular file, same size and modified time) and refuses system locations such as Windows or `/usr`.
- It also refuses to remove every copy of a set of identical files.
- Only files can be moved. Folders are never removed by FolderAtlas.
- Restoring from the trash is not guaranteed on external or network drives.
- Sizes are logical file sizes. Hard links, sparse files and compression mean they can differ from physical disk usage.
