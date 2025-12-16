@echo off
setlocal

pushd ui
if not exist node_modules (
  npm install
)
npm run build
popd

cargo build -p autokeyboard-gui --release
