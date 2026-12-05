# Simple Video Downloader || The EGUI Option

**This is a real treat**
---
## Prereq:

You will need:
- yt-dlp (IN PATH)
- Node.js (IN PATH)
- probably ffmpeg

### What is it? 
It's a program that leeches off of yt-dlp, but solves a small issue that I had while using yt-dlp: concurrent downloads. This solves this issue for me

### How to use? 
Simply open the program, read the little instructions, and it should be alright.

##### More details:
- this program saves a path specified.
- does not show the details of individual downloads.
- ALWAYS uses the command      `yt-dlp --js-runtimes node "(the link you enter)"` under its hood
- **WILL ONLY WORK FOR PUBLIC VIDEOS**
- Does not comprimise on speed. I tried to make this program real light.

### GUI VERSION:

Should work the exact same as before except this version is likely nicer. 
- Uses more system resources. 
- Not optimized properly (prob)
- has options to easily change browser cookies, upload from a cookies.txt (in yt-dlp format)
- has options to paste links from clipboard
- has a viewable progress bar
- is super awesome
