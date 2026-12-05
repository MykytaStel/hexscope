### Changed

- **Very large Office documents and archives stop at an aggregate metadata limit**: the page admits 512 MiB of expanded metadata and 256 MiB of reads per file; the command line admits 2 GiB and 1 GiB. A file that reaches a limit is reported incomplete, not damaged, and findings already read are kept. Typical documents are far below these limits.
