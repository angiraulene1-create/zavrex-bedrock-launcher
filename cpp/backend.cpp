#include "backend.hpp"

#include <cstdlib>
#include <cstring>
#include <string>
#include <unistd.h>
#include <sys/stat.h>

static bool file_exists(const char* path) {
    struct stat st;
    return stat(path, &st) == 0 && (st.st_mode & S_IXUSR);
}

static bool command_exists(const char* cmd) {
    std::string check = "command -v ";
    check += cmd;
    check += " >/dev/null 2>&1";
    return std::system(check.c_str()) == 0;
}

static std::string home_dir() {
    const char* h = std::getenv("HOME");
    return h ? std::string(h) : std::string();
}

static void copy_out(const std::string& s, char* out, int out_len) {
    if (!out || out_len <= 0) return;
    std::snprintf(out, out_len, "%s", s.c_str());
}

extern "C" int mc_detect_backend(char* out_path, int out_path_len) {
    // 1. Native UI binary
    if (command_exists("mcpelauncher-ui-qt")) {
        copy_out("mcpelauncher-ui-qt", out_path, out_path_len);
        return 1;
    }
    // 2. Native client binary
    if (command_exists("mcpelauncher-client")) {
        copy_out("mcpelauncher-client", out_path, out_path_len);
        return 2;
    }
    // 3. Flatpak installation
    if (command_exists("flatpak")) {
        int rc = std::system("flatpak info io.mrarm.mcpelauncher >/dev/null 2>&1");
        if (rc == 0) {
            copy_out("io.mrarm.mcpelauncher", out_path, out_path_len);
            return 3;
        }
    }
    // 4. Common AppImage locations
    std::string home = home_dir();
    if (!home.empty()) {
        std::string p1 = home + "/Applications/mcpelauncher-ui-qt.AppImage";
        std::string p2 = home + "/.local/share/mcpelauncher/mcpelauncher-ui-qt";
        if (file_exists(p1.c_str())) { copy_out(p1, out_path, out_path_len); return 4; }
        if (file_exists(p2.c_str())) { copy_out(p2, out_path, out_path_len); return 4; }
    }
    copy_out("", out_path, out_path_len);
    return 0;
}

extern "C" const char* mc_backend_name(int code) {
    switch (code) {
        case 1: return "mcpelauncher-ui-qt (nativo)";
        case 2: return "mcpelauncher-client (nativo)";
        case 3: return "Flatpak (io.mrarm.mcpelauncher)";
        case 4: return "AppImage/instalación local";
        default: return "No detectado";
    }
}

extern "C" int mc_launch_backend(int code, const char* path) {
    if (code <= 0 || !path) return -1;

    // Fork+exec so the GUI launcher can exit cleanly.
    pid_t pid = fork();
    if (pid < 0) return -1;
    if (pid == 0) {
        // Child: detach from parent session a bit
        setsid();
        if (code == 3) {
            execlp("flatpak", "flatpak", "run", path, (char*)nullptr);
        } else {
            execlp(path, path, (char*)nullptr);
        }
        _exit(127);
    }
    // Parent: success if forked
    return 0;
}
