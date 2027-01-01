package org.tideisle.game;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.system.ErrnoException;
import android.system.Os;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.inputmethod.InputMethodManager;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicLong;
import java.util.function.BooleanSupplier;
import quad_native.QuadNative;

/** UI 线程负责窗口和 IME；EGL、音频及游戏主循环均交给 miniquad。 */
@SuppressWarnings("deprecation")
public final class MainActivity extends Activity {
    private static final String MIGRATION_MARKER = ".storage-migrated";
    private static final String[] MIGRATION_DIRS = {"Saves", "TideIsle"};
    private static final int MIGRATE_OK = 0;
    private static final int MIGRATE_FAILED = 1;
    private static final int MIGRATE_CANCELLED = 2;
    private static final String MIGRATION_FALLBACK =
        "存档迁移失败，继续使用旧目录，下次启动会重试\nSave migration failed; using old folder, will retry next launch";
    private static final Object STORAGE_LOCK = new Object();
    private static volatile File storageRoot;
    private static volatile File cacheRoot;
    private static volatile boolean nativeLoaded;
    // Macroquad 的 GL 上下文属于进程唯一的渲染线程。系统重建 Activity 时
    // 只替换 Surface 和 UI 回调目标，不重复启动 Rust，也不保留已销毁窗口。
    private static final NativeHost HOST = new NativeHost();

    // Android/data/<包名>/files 是应用专属外部目录，无需存储权限；Android 11+ 的 scoped storage
    // 使普通文件管理器无法访问该目录，用户备份请走游戏内整岛 ZIP 导入导出（SAF）。
    static File storageRoot(Activity activity) {
        File root = storageRoot;
        return root != null ? root : activity.getFilesDir();
    }

    static File activeStorageRoot() {
        return storageRoot;
    }

    static File cacheRoot() {
        return cacheRoot;
    }

    static boolean nativeLoaded() {
        return nativeLoaded;
    }

    // 重建或迁移期间仍能识别旧目录与新目录中的存档文件。
    static List<File> storageCandidates(Activity activity) {
        List<File> roots = new ArrayList<>();
        File active = storageRoot;
        if (active != null) roots.add(active);
        File internal = activity.getFilesDir();
        if (internal != null && !roots.contains(internal)) roots.add(internal);
        File external = activity.getExternalFilesDir(null);
        if (external != null && !roots.contains(external)) roots.add(external);
        return roots;
    }

    private static int countTree(File source, long[] bytes, BooleanSupplier running) {
        if (!running.getAsBoolean()) return MIGRATE_CANCELLED;
        if (!source.exists()) return MIGRATE_OK;
        if (source.isDirectory()) {
            File[] children = source.listFiles();
            if (children == null) return MIGRATE_FAILED;
            for (File child : children) {
                int result = countTree(child, bytes, running);
                if (result != MIGRATE_OK) return result;
            }
            return MIGRATE_OK;
        }
        if (source.isFile()) bytes[0] += source.length();
        return MIGRATE_OK;
    }

    private static int copyFile(File source, File target, AtomicLong done, BooleanSupplier running) {
        if (!running.getAsBoolean()) return MIGRATE_CANCELLED;
        long length = source.length();
        if (target.exists()) {
            if (target.isFile() && target.length() == length) {
                done.addAndGet(length);
                return MIGRATE_OK;
            }
            if (!target.delete()) return MIGRATE_FAILED;
        }
        File parent = target.getParentFile();
        if (parent != null && !parent.exists() && !parent.mkdirs()) return MIGRATE_FAILED;
        File temp = new File(target.getPath() + ".migrating");
        boolean renamed = false;
        try (InputStream in = new FileInputStream(source);
             FileOutputStream out = new FileOutputStream(temp)) {
            byte[] buffer = new byte[65536];
            long copied = 0;
            for (int n; (n = in.read(buffer)) != -1;) {
                if (!running.getAsBoolean()) return MIGRATE_CANCELLED;
                out.write(buffer, 0, n);
                copied += n;
                done.addAndGet(n);
            }
            out.flush();
            if (copied != length || temp.length() != length) return MIGRATE_FAILED;
            if (!temp.renameTo(target)) return MIGRATE_FAILED;
            renamed = true;
        } catch (Exception error) {
            return MIGRATE_FAILED;
        } finally {
            if (!renamed) temp.delete();
        }
        target.setLastModified(source.lastModified());
        return target.isFile() && target.length() == length ? MIGRATE_OK : MIGRATE_FAILED;
    }

    private static int copyMissing(File source, File target, AtomicLong done, BooleanSupplier running) {
        if (!running.getAsBoolean()) return MIGRATE_CANCELLED;
        if (source.isDirectory()) {
            if (!target.exists() && !target.mkdirs()) return MIGRATE_FAILED;
            File[] children = source.listFiles();
            if (children == null) return MIGRATE_FAILED;
            for (File child : children) {
                int result = copyMissing(child, new File(target, child.getName()), done, running);
                if (result != MIGRATE_OK) return result;
            }
            return MIGRATE_OK;
        }
        if (!source.isFile()) return MIGRATE_OK;
        return copyFile(source, target, done, running);
    }

    private static boolean writeMarker(File target) {
        if (!target.exists() && !target.mkdirs()) return false;
        File temp = new File(target, MIGRATION_MARKER + ".tmp");
        File marker = new File(target, MIGRATION_MARKER);
        try (FileOutputStream out = new FileOutputStream(temp)) {
            out.write('1');
            out.flush();
            out.getFD().sync();
        } catch (Exception error) {
            temp.delete();
            return false;
        }
        if (!temp.renameTo(marker)) {
            temp.delete();
            return false;
        }
        return true;
    }

    // 旧版本把存档放在应用私有目录；首次升级时复制到外部目录，保留旧文件作为回退。
    // 只有全部文件写入并校验完成才写标记，失败时继续使用旧内部目录。
    private static int migrateStorage(
            File internal, File external, AtomicLong done, AtomicLong total, BooleanSupplier running) {
        File marker = new File(external, MIGRATION_MARKER);
        if (marker.isFile()) {
            total.set(1);
            done.set(1);
            return MIGRATE_OK;
        }
        long[] bytes = new long[1];
        for (String name : MIGRATION_DIRS) {
            int result = countTree(new File(internal, name), bytes, running);
            if (result != MIGRATE_OK) return result;
        }
        total.set(bytes[0]);
        done.set(0);
        for (String name : MIGRATION_DIRS) {
            File source = new File(internal, name);
            if (!source.exists()) continue;
            int result = copyMissing(source, new File(external, name), done, running);
            if (result != MIGRATE_OK) return result;
        }
        if (bytes[0] > 0 && done.get() < bytes[0]) return MIGRATE_FAILED;
        return writeMarker(external) ? MIGRATE_OK : MIGRATE_FAILED;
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
                SaveBrowser browser = a.saveBrowser;
                if (!a.isDestroyed() && !a.isFinishing() && browser != null) {
                    browser.show(new java.io.File(path), english);
                }
            });
        }
        public void pickSaveImport(long requestId, boolean english) {
            MainActivity a = current;
            if (a == null) {
                SaveBrowser.fail(requestId, SaveBrowser.KIND_IMPORT);
                return;
            }
            a.runOnUiThread(() -> {
                SaveBrowser browser = a.saveBrowser;
                if (!a.isDestroyed() && !a.isFinishing() && browser != null) {
                    browser.pickImport(requestId, english);
                } else {
                    SaveBrowser.fail(requestId, SaveBrowser.KIND_IMPORT);
                }
            });
        }
        public void pickSaveExport(long requestId, String source, String name, boolean english) {
            MainActivity a = current;
            if (a == null) {
                SaveBrowser.fail(requestId, SaveBrowser.KIND_EXPORT);
                return;
            }
            a.runOnUiThread(() -> {
                SaveBrowser browser = a.saveBrowser;
                if (!a.isDestroyed() && !a.isFinishing() && browser != null) {
                    browser.pickExport(requestId, new java.io.File(source), name, english);
                } else {
                    SaveBrowser.fail(requestId, SaveBrowser.KIND_EXPORT);
                }
            });
        }
        public void cancelSaveTransfer(long requestId) {
            MainActivity a = current;
            if (a != null) a.runOnUiThread(() -> {
                SaveBrowser browser = a.saveBrowser;
                if (browser != null) browser.cancel(requestId);
            });
        }
        public android.content.res.AssetManager getAssets() {
            MainActivity a = current;
            return a == null ? null : a.getAssets();
        }
    }

    private SaveBrowser saveBrowser;
    private GameSurface game;
    private boolean fullscreen = true;
    private boolean resumed;
    private volatile boolean destroyed;
    private Handler migrationHandler;
    private Runnable migrationTick;
    private ProgressBar migrationBar;
    private TextView migrationLabel;
    private final AtomicLong migrateDone = new AtomicLong();
    private final AtomicLong migrateTotal = new AtomicLong();

    @Override protected void onActivityResult(int request, int result, android.content.Intent data) {
        super.onActivityResult(request, result, data);
        if (saveBrowser != null) saveBrowser.onActivityResult(request, result, data);
    }

    @Override protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        destroyed = false;
        cacheRoot = getCacheDir();
        // 未完成的文档选择器请求持久化在 SharedPreferences，由新实例按 requestId 恢复并关联结果。
        saveBrowser = new SaveBrowser(this);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        initializeStorage();
    }

    private void initializeStorage() {
        File root = storageRoot;
        if (root != null) {
            startGame(root);
            return;
        }
        File internal = getFilesDir();
        File external = getExternalFilesDir(null);
        if (external == null || external.equals(internal)) {
            if (internal == null) throw new IllegalStateException("No app storage directory");
            startGame(internal);
            return;
        }
        if (new File(external, MIGRATION_MARKER).isFile()) {
            startGame(external);
            return;
        }
        boolean hasOld = new File(internal, "Saves").exists() || new File(internal, "TideIsle").exists();
        if (!hasOld) {
            if (writeMarker(external)) startGame(external);
            else {
                Toast.makeText(this, MIGRATION_FALLBACK, Toast.LENGTH_LONG).show();
                startGame(internal);
            }
            return;
        }
        showMigrationProgress();
        startMigration(internal, external);
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    private void showMigrationProgress() {
        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(Color.rgb(0x10, 0x29, 0x3B));
        root.setPadding(dp(24), 0, dp(24), 0);
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        TextView label = new TextView(this);
        label.setTextColor(Color.rgb(0xF4, 0xEF, 0xE1));
        label.setTextSize(18);
        label.setGravity(Gravity.CENTER);
        label.setText("正在迁移旧存档…\nMigrating old save data…");
        ProgressBar bar = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        bar.setMax(1000);
        bar.setIndeterminate(true);
        box.addView(label, new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        LinearLayout.LayoutParams barParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        barParams.topMargin = dp(20);
        box.addView(bar, barParams);
        root.addView(box, new FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.CENTER));
        setContentView(root);
        migrationLabel = label;
        migrationBar = bar;
    }

    private void startMigration(File internal, File external) {
        migrateDone.set(0);
        migrateTotal.set(0);
        migrationHandler = new Handler(Looper.getMainLooper());
        migrationTick = new Runnable() {
            @Override public void run() {
                if (destroyed || isFinishing() || migrationBar == null) return;
                long total = migrateTotal.get();
                long done = migrateDone.get();
                if (total > 0) {
                    int permille = (int) Math.min(1000, done * 1000 / total);
                    migrationBar.setIndeterminate(false);
                    migrationBar.setProgress(permille);
                    migrationLabel.setText("正在迁移旧存档… " + permille / 10 + "%\nMigrating old saves… "
                        + (done / (1024 * 1024)) + " / " + (total / (1024 * 1024)) + " MiB");
                }
                migrationHandler.postDelayed(this, 100);
            }
        };
        migrationHandler.post(migrationTick);
        new Thread(() -> {
            int result;
            try {
                synchronized (STORAGE_LOCK) {
                    result = migrateStorage(internal, external, migrateDone, migrateTotal, () -> !destroyed);
                }
            } catch (Throwable error) {
                result = MIGRATE_FAILED;
            }
            final int outcome = result;
            runOnUiThread(() -> finishMigration(outcome, internal, external));
        }, "StorageMigration").start();
    }

    private void finishMigration(int outcome, File internal, File external) {
        if (migrationHandler != null && migrationTick != null) {
            migrationHandler.removeCallbacks(migrationTick);
        }
        migrationHandler = null;
        migrationTick = null;
        migrationBar = null;
        migrationLabel = null;
        if (destroyed || isFinishing()) return;
        if (outcome == MIGRATE_OK) {
            startGame(external);
        } else if (outcome == MIGRATE_FAILED) {
            Toast.makeText(this, MIGRATION_FALLBACK, Toast.LENGTH_LONG).show();
            startGame(internal);
        }
    }

    private void startGame(File storage) {
        if (destroyed || isFinishing()) return;
        storageRoot = storage;
        // Os 没有公开的 chdir；Rust 的 quad_main 读取 HOME 并调用 set_current_dir。
        try {
            String dir = storage.getAbsolutePath();
            Os.setenv("HOME", dir, true);
            Os.setenv("LOCALAPPDATA", dir, true);
            Os.setenv("TMPDIR", getCacheDir().getAbsolutePath(), true);
        } catch (ErrnoException e) {
            throw new IllegalStateException("Cannot initialize app storage", e);
        }
        if (!nativeLoaded) {
            System.loadLibrary("tideisle");
            nativeLoaded = true;
        }
        HOST.current = this;
        if (!HOST.started) {
            QuadNative.activityOnCreate(HOST);
            HOST.started = true;
        }
        if (resumed) QuadNative.activityOnResume();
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
        resumed = true;
        if (nativeLoaded) {
            QuadNative.activityOnResume();
            applyBars();
        }
    }
    @Override protected void onPause() {
        resumed = false;
        if (game != null) game.cancelInput();
        if (nativeLoaded) QuadNative.activityOnPause();
        super.onPause();
    }
    @Override protected void onDestroy() {
        destroyed = true;
        if (game != null) {
            game.detachNative();
            game = null;
        }
        if (migrationHandler != null && migrationTick != null) {
            migrationHandler.removeCallbacks(migrationTick);
        }
        // 仅真正退出时取消未完成请求；Activity 重建或进程被杀时保留请求，由新实例恢复并依赖超时兜底。
        if (saveBrowser != null) saveBrowser.onHostDestroy(isFinishing());
        // 无窗口时原生线程阻塞等待。进程存活期间允许新窗口接续本局。
        if (HOST.current == this) HOST.current = null;
        super.onDestroy();
    }
    @Override public void onBackPressed() {
        if (game != null) game.tap(KeyEvent.KEYCODE_ESCAPE);
        else super.onBackPressed();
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
            if (isDestroyed() || game == null) return;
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