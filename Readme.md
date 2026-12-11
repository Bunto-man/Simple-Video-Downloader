# Simple Video Downloader || The EGUI Update

### Prereq:

You will need:
- yt-dlp (IN PATH)
- Node.js (IN PATH)
- Curl (IN PATH)
- **FIREFOX BROWSER** (to log into websites for cookies)
- read **installation**

## Installation:
Windows:\
with package manager 'scoop' (the best one), or any other installer or manager:
```
#update and autoremove old versions:
scoop update *
scoop cleanup *
#install newest ffmpeg for windows & other stuff
scoop install ffmpeg-essentials
scoop install nodejs
scoop install curl
```
On Linux (Distros using sudo):
```
#update and autoremove old versions
sudo apt update && sudo apt upgrade
sudo apt autoremove
#install ffmpeg for Linux and other stuff
sudo apt install ffmpeg && sudo apt install curl && sudo apt install nodejs
```

### What is it? 
It's a program that leeches off of yt-dlp via command line, but solves a small issue that I had while using yt-dlp: concurrent downloads. This solves this issue for me. \
Basically, it's a shiny wrapper for yt-dlp

### How to use? 
Simply open the program and start downloading, as long as you followed installation instructions.

##### More details:
- this program saves a path specified.
- Pulls cookies from any browser that you want, but firefox has proven to be most reliable.

### GUI VERSION:

*Should work the exact same as before except this version is likely nicer.* 
---
- Uses more system resources. (sadly)
- has options to easily change browser cookies, upload from a cookies.txt (in yt-dlp format)
- has options to paste links from clipboard
- has a viewable progress bar
- fixed websites like twitter blocking cookies from being accessed
- fixed a small error where cloudflare blocks the downloader
- Tested and works on most sites supported by YT-DLP.
