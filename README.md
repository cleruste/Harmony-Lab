
<div align="center">

| | | 
|:---:|:---:|
| <img src="assets/piano.jpg" width="260"> | <img src="assets/guitar.jpg" width="260"> |
| *piano* | *guitar* |
    
</div>

## · web version

play it in the browser: **https://cleruste.github.io/Harmony-Lab/**

the prebuilt static site lives in `docs/` and is served by GitHub Pages (settings → pages → deploy from branch → `/docs`). to rebuild it after changing the code:

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
cd harmony-lab
trunk serve        # local preview at http://127.0.0.1:8080
trunk build --release --public-url ./ && rm -rf ../docs && cp -r dist ../docs && touch ../docs/.nojekyll
```

## · audio dependencies

| distro          | command                                      |
| --------------- | -------------------------------------------- |
| arch based      | `sudo pacman -S alsa-lib pkg-config`         |
| debian / ubuntu | `sudo apt install libasound2-dev pkg-config` |
| fedora          | `sudo dnf install alsa-lib-devel pkg-config` |
| opensuse        | `sudo zypper install alsa-devel pkg-config`  |

## · install

grab `harmony.AppImage` from [releases](https://github.com/lorediggia/harmony-lab/releases) 

```bash
chmod +x harmony.AppImage && ./harmony.AppImage
```

## · build from source

```bash
git clone https://github.com/lorediggia/harmony-lab.git
cd harmony-lab/harmony-lab
cargo run --release
```

