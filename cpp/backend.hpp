#pragma once

extern "C" {
    // Returns a static string describing the detected backend.
    // 0 = none, 1 = mcpelauncher-ui-qt, 2 = mcpelauncher-client, 3 = flatpak mcpelauncher, 4 = appimage
    int mc_detect_backend(char* out_path, int out_path_len);
    const char* mc_backend_name(int code);
    int mc_launch_backend(int code, const char* path);
}
