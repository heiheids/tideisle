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
import quad_native.QuadNative;

/** UI 线程负责窗口和 IME；EGL、音频及游戏主循环均交给 miniquad。 */
@SuppressWarnings("deprecation")
public final class MainActivity extends Activity {
    // Macroquad 的 GL 上下文属于进程唯一的渲染线程。系统重建 Activity 时
    // 只替换 Surface 和 UI 回调目标，不重复启动 Rust，也不保留已销毁窗口。
    private static final NativeHost HOST = new NativeHost();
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
        public android.content.res.AssetManager getAssets() {
            MainActivity a = current;
            return a == null ? null : a.getAssets();
        }
    }
    private final SaveBrowser saveBrowser = new SaveBrowser(this);
    @Override protected void onActivityResult(int request, int result, android.content.Intent data) {
        super.onActivityResult(request, result, data);
        if (request == SaveBrowser.EXPORT) saveBrowser.finishExport(result, data);
    }
    private GameSurface game;
    private boolean fullscreen = true;

    @Override protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        // Os 没有公开的 chdir；Rust 的 quad_main 读取 HOME 并调用 set_current_dir。
        try {
            String dir = getFilesDir().getAbsolutePath();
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
