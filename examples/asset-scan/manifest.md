# asset-scan examples

`asset-scan` writes into the `--out` directory: `assets_manifest.json`, `assets_manifest.csv`, `assets_manifest.md`.

| # | file | options used | what it shows |
|---|------|--------------|---------------|
| 01 | 01-images-all\assets_manifest.json/.csv/.md | --scan-dir sources\images | every file in the images folder, no extension filter (9 files) |
| 02 | 02-images-png-hashed\... | --scan-dir sources\images --ext png --hash | png filter and SHA-256 for every file (9 hashed, 0 duplicate groups) |
| 03 | 03-examples-mp4\... | --scan-dir examples root --ext mp4 | only mp4 assets from the whole examples tree (36 at run time) |
| 04 | 04-examples-png\... | --scan-dir examples root --ext png | only png assets from the tree |
| 05 | 05-sources-wav\... | --scan-dir sources --ext wav | the 3 wav files in sources |
| 06 | 06-sources-mp4-limit-2\... | --scan-dir sources --ext mp4 --limit 2 | mp4 filter plus a 2-file cap |
| 07 | 07-examples-limit-10\... | --scan-dir examples root --limit 10 | no ext filter, first 10 files |
| 08 | 08-examples-mp4-png-hash\... | --scan-dir examples root --ext mp4 --ext png --hash --hash-limit-mb 1 | two --ext filters; files above 1 MB stay unhashed, the rest get SHA-256 (39 of 47 hashed) |
| 09 | 09-sources-hashed\... | --scan-dir sources --hash | whole sources tree with hashes (18 files, 0 duplicate groups) |
| 10 | 10-examples-multi-ext\... | --scan-dir examples root --ext mp4 --ext wav --ext png --limit 50 | three --ext filters combined with a 50-file cap |
