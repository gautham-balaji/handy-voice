# Windows build setup (run in PowerShell; open a NEW terminal after installs)

Probably already present (not yet verified): Rust (rustup/cargo), VS Code. Check git with `git --version`.

    winget install --id Kitware.CMake -e
    winget install --id KhronosGroup.VulkanSDK -e
    winget install --id Oven-sh.Bun -e
    winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

Verify (new terminal):

    cmake --version; bun --version; rustc --version; echo $env:VULKAN_SDK
    & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath

Then:

    powershell -ExecutionPolicy Bypass -File scripts\apply-patches.ps1   # recreates the patched Handy in handy-upstream
    cd handy-upstream; bun install; bun tauri dev

Full steps: docs/BUILDING.md.

Tips for this 16 GB laptop: close Chrome/VS Code heavy tabs before the first build; set CARGO_BUILD_JOBS=4 to cap peak RAM.
Upstream reference: BUILD.md in the Handy repo.
