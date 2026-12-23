# gallery examples

`gallery` writes into the `--out` directory: `gallery_manifest.json` + `gallery.html`.

| # | file | options used | what it shows |
|---|------|--------------|---------------|
| 01 | 01-sources\gallery_manifest.json/gallery.html | --scan-dir sources | 17 media files from the sources tree, default title |
| 02 | 02-sources-titled\... | --scan-dir sources --title "Source Media" | same scan with a custom title |
| 03 | 03-images\... | --scan-dir sources\images | 9 images only |
| 04 | 04-images-limited\... | --scan-dir sources\images --title "Source Images" --limit 5 | limit cuts the list to 5 items |
| 05 | 05-examples-limit-25\... | --scan-dir examples root --limit 25 | recursive scan of the whole examples tree, capped at 25 |
| 06 | 06-examples-limit-100\... | --scan-dir examples root --limit 100 --title "Examples root (100 cap)" | 100 of the tree's media files |
| 07 | 07-examples-all\... | --scan-dir examples root --limit 500 --title "Examples root (all)" | effectively everything in the tree (169 at run time) |
| 08 | 08-sources-limit-3\... | --scan-dir sources --limit 3 | smallest cap - 3 items |
| 09 | 09-sources-limit-50\... | --scan-dir sources --title "Sources, 50 cap" --limit 50 | 50 cap above the 17 files, so all of sources |
| 10 | 10-examples-default\... | --scan-dir examples root | default title and default limit 200 |
