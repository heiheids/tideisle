package org.tideisle.game;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.os.Build;
import android.os.Bundle;
import android.system.ErrnoException;
import android.system.Os;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.inputmethod.InputMethodManager;
import android.widget.FrameLayout;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import quad_native.QuadNative;

/** UI 线程负责窗口和 IME；EGL、音频及游戏主循环均交给 miniquad。 */
@SuppressWarnings("deprecation")
public final class MainActivity extends Activity {
    private static volatile File storageRoot;
    // Macroquad 的 GL 上下文属于进程唯一的渲染线程。系统重建 Activity 时
    // 只替换 Surface 和 UI 回调目标，不重复启动 Rust，也不保留已销毁窗口。
    private static final NativeHost HOST = new NativeHost();

    // Android/data/<包名>/files 无需存储权限，也能被多数文件管理器访问。
    static File storageRoot(Activity activity) {
        File root = storageRoot;
        if (root == null) {
            File external = activity.getExternalFilesDir(null);
            root = external != null ? external : activity.getFilesDir();
            storageRoot = root;
        }
        return root;
    }

    private static boolean copyMissing(File source, File target) {
        if (source.isDirectory()) {
            if (!target.exists() && !target.mkdirs()) return false;
            File[] children = source.listFiles();
            if (children == null) return false;
            for (File child : children) {
                if (!copyMissing(child, new File(target, child.getName()))) return false;
            }
            return true;
        }
        if (!source.isFile() || target.exists()) return true;
        File parent = target.getParentFile();
        if (parent != null && !parent.exists() && !parent.mkdirs()) return false;
        File temp = new File(target.getPath() + ".migrating");
        try (InputStream in = new FileInputStream(source);
             OutputStream out = new FileOutputStream(temp)) {
            byte[] buffer = new byte[32768];
            for (int n; (n = in.read(buffer)) != -1;) out.write(buffer, 0, n);
        } catch (IOException error) {
            temp.delete();
            return false;
        }
        if (!temp.renameTo(target)) {
            temp.delete();
            return false;
        }
        target.setLastModified(source.lastModified());
        return true;
    }

    // 旧版本把存档放在应用私有目录；首次升级时复制到外部目录，保留旧文件作为回退。
    private void migrateStorage(File target) {
        File internal = getFilesDir();
        if (internal.equals(target)) return;
        File marker = new File(target, ".storage-migrated");
        if (marker.exists()) return;
        boolean ok = true;
        for (String name : new String[] {"Saves", "TideIsle"}) {
            File source = new File(internal, name);
            if (source.exists() && !copyMissing(source, new File(target, name))) ok = false;
        }
        if (!ok) return;
        try {
            if (!target.exists() && !target.mkdirs()) return;
            if (!marker.exists()) marker.createNewFile();
        } catch (IOException ignored) {}
    }
    public static final class NativeHost {
        private volatile MainActivity current;
        private boolean started;
        // 仅由游戏主动退出调用。切后台、锁屏和窗口重建不走这里。
        public void finishGame() {
            new android.os.Handler(android.os.Looper.getMainLooper()).post(() -> {
                MainActivity a = current;
                if (a != null && !a.isDestroyed()) a.finishAndRemoveTask();
                // 进程级的引擎和音频不能重新初始化；存档已完成，下一次从冷启动进入。
                System.exit(0);
            });
        }
        public void setFullScreen(boolean value) {
            MainActivity a = current;
            if (a != null) a.setFullScreen(value);
        }
        public void showKeyboard(boolean value) {
            MainActivity a = current;
            if (a != null) a.showKeyboard(value);
        }
        public String getClipboardText() {
            MainActivity a = current;
            return a == null ? null : a.getClipboardText();
        }
        public void setClipboardText(String value) {
            MainActivity a = current;
            if (a != null) a.setClipboardText(value);
        }
        public void openSaveFolder(String path, boolean english) {
            MainActivity a = current;
            if (a != null) a.runOnUiThread(() -> {
                if (!a.isDestroyed() && !a.isFinishing()) a.saveBrowser.show(new java.io.File(path), english);
            });
        }
        public void pickSaveImport(boolean english) {
            MainActivity a = current;
            if (a == null) {
                SaveBrowser.report(SaveBrowser.KIND_IMPORT, SaveBrowser.ERROR, null);
                return;
            }
            a.runOnUiThread(() -> {
                if (!a.isDestroyed() && !a.isFinishing()) a.saveBrowser.pickImport(english);
                else SaveBrowser.report(SaveBrowser.KIND_IMPORT, SaveBrowser.ERROR, null);
            });
        }
        public void pickSaveExport(String source, String name, boolean english) {
            MainActivity a = current;
            if (a == null) {
                SaveBrowser.report(SaveBrowser.KIND_EXPORT, SaveBrowser.ERROR, null);
                return;
            }
            a.runOnUiThread(() -> {
                if (!a.isDestroyed() && !a.isFinishing())
                    a.saveBrowser.pickExport(new java.io.File(source), name, english);
                else SaveBrowser.report(SaveBrowser.KIND_EXPORT, SaveBrowser.ERROR, null);
            });
        }
        public android.content.res.AssetManager getAssets() {
            MainActivity a = current;
            return a == null ? null : a.getAssets();
        }
    }
    private final SaveBrowser saveBrowser = new SaveBrowser(this);
    @Override protected void onActivityResult(int request, int result, android.content.Intent data) {
        super.onActivityResult(request, result, data);
        saveBrowser.onActivityResult(request, result, data);
    }
    private GameSurface game;
    private boolean fullscreen = true;

    @Override protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        // Os 没有公开的 chdir；Rust 的 quad_main 读取 HOME 并调用 set_current_dir。
        File storage = storageRoot(this);
        migrateStorage(storage);
        try {
            String dir = storage.getAbsolutePath();
            Os.setenv("HOME", dir, true);
            Os.setenv("LOCALAPPDATA", dir, true);
            Os.setenv("TMPDIR", getCacheDir().getAbsolutePath(), true);
        } catch (ErrnoException e) {
            throw new IllegalStateException("Cannot initialize app storage", e);
        }
        System.loadLibrary("tideisle");
        HOST.current = this;
        if (!HOST.started) {
            QuadNative.activityOnCreate(HOST);
            HOST.started = true;
        }
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        game = new GameSurface(this);
        FrameLayout root = new FrameLayout(this);
        root.addView(game);
        // 仅缩小实际 Surface，不独立缩放触点。刘海和系统输入法不应盖住按钮。
        root.setOnApplyWindowInsetsListener((v, insets) -> {
            int l = 0, t = 0, r = 0, b = 0;
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets safe = insets.getInsets(
                    WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                l = safe.left; t = safe.top; r = safe.right; b = safe.bottom;
            } else {
                if (Build.VERSION.SDK_INT >= 28 && insets.getDisplayCutout() != null) {
                    l = insets.getDisplayCutout().getSafeInsetLeft();
                    t = insets.getDisplayCutout().getSafeInsetTop();
                    r = insets.getDisplayCutout().getSafeInsetRight();
                }
                if (insets.getSystemWindowInsetBottom() > insets.getStableInsetBottom())
                    b = insets.getSystemWindowInsetBottom();
            }
            v.setPadding(l, t, r, b);
            return insets;
        });
        setContentView(root);
        game.requestFocus();
        applyBars();
    }

    private void applyBars() {
        // activityOnCreate 的同步回调早于 setContentView，Android 15 此时尚无 DecorView。
        if (game == null) return;
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController bars = getWindow().getInsetsController();
            if (bars == null) return;
            bars.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            if (fullscreen) bars.hide(WindowInsets.Type.systemBars());
            else bars.show(WindowInsets.Type.systemBars());
        } else {
            getWindow().getDecorView().setSystemUiVisibility(fullscreen ?
                View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION |
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_LAYOUT_STABLE |
                View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN : 0);
        }
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (game == null) return;
        if (focused) applyBars(); else game.cancelInput();
    }
    @Override protected void onResume() {
        super.onResume();
        QuadNative.activityOnResume();
        applyBars();
    }
    @Override protected void onPause() {
        game.cancelInput();
        QuadNative.activityOnPause();
        super.onPause();
    }
    @Override protected void onDestroy() {
        game.detachNative();
        // 窗口销毁时中止尚未返回的文件选择器，避免渲染线程一直等待结果。
        QuadNative.pickerResult(-1, SaveBrowser.ERROR, null);
        // 无窗口时原生线程阻塞等待。进程存活期间允许新窗口接续本局。
        if (HOST.current == this) HOST.current = null;
        super.onDestroy();
    }
    @Override public void onBackPressed() {
        game.tap(KeyEvent.KEYCODE_ESCAPE);
    }

    // 以下四个公开方法名和签名由 miniquad 的 Android 后端按字符串查找。
    public void setFullScreen(boolean enabled) {
        runOnUiThread(() -> {
            if (isDestroyed()) return;
            fullscreen = enabled;
            applyBars();
        });
    }
    public void showKeyboard(boolean show) {
        runOnUiThread(() -> {
            if (isDestroyed()) return;
            InputMethodManager ime = getSystemService(InputMethodManager.class);
            if (show) {
                game.requestFocus();
                ime.restartInput(game);
                ime.showSoftInput(game, InputMethodManager.SHOW_IMPLICIT);
            } else {
                ime.hideSoftInputFromWindow(game.getWindowToken(), 0);
                applyBars();
            }
        });
    }
    public String getClipboardText() {
        ClipData clip = getSystemService(ClipboardManager.class).getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) return null;
        CharSequence value = clip.getItemAt(0).getText();
        return value == null ? null : value.toString();
    }
    public void setClipboardText(String text) {
        getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("TideIsle", text));
    }
}
