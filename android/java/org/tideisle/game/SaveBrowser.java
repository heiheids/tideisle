package org.tideisle.game;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.widget.Toast;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import quad_native.QuadNative;

/**
 * 存档位于应用专属外部目录（Android/data/<包名>/files/Saves）。Android 11+ 的 scoped storage
 * 使普通文件管理器不可见该目录，备份请通过系统文档选择器（SAF）导入导出整岛 ZIP，无需存储权限。
 * 传输请求按 request id 持久化到 SharedPreferences，Activity 重建或进程重启后可继续关联结果。
 */
final class SaveBrowser {
    static final int EXPORT = 817;
    static final int KIND_IMPORT = 0;
    static final int KIND_EXPORT = 1;
    static final int CANCELLED = 0;
    static final int OK = 1;
    static final int ERROR = 2;
    // 与 Rust archive::MAX_ZIP（17 MiB 单条上限 + 128 MiB 相册 + 256 * 256 额外头）一致。
    private static final long MAX_ZIP = 145L * 1024 * 1024 + 64L * 1024;
    private static final String PREFS = "save_transfer";
    private static final String RESULT_PREFIX = "tideisle-result-";
    private static final Object LOCK = new Object();

    private static final class Request {
        final long id;
        final int kind;
        final String source;
        final int code;
        Request(long id, int kind, String source, int code) {
            this.id = id;
            this.kind = kind;
            this.source = source;
            this.code = code;
        }
    }

    private final Activity activity;
    private boolean english;

    SaveBrowser(Activity activity) {
        this.activity = activity;
    }

    private static int requestCode(long requestId, int kind) {
        return 0x2000 | (((int) (requestId & 0x0FFFL)) << 1) | (kind == KIND_EXPORT ? 1 : 0);
    }

    private static Request loadPendingRequest(Context context) {
        SharedPreferences prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        long id = prefs.getLong("request_id", 0L);
        if (id == 0L) return null;
        int kind = prefs.getInt("kind", -1);
        int code = prefs.getInt("code", -1);
        if ((kind != KIND_IMPORT && kind != KIND_EXPORT) || code < 0) return null;
        String source = prefs.getString("source", null);
        return new Request(id, kind, source == null || source.isEmpty() ? null : source, code);
    }

    private static boolean savePendingRequest(Context context, Request request) {
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
            .putLong("request_id", request.id)
            .putInt("kind", request.kind)
            .putInt("code", request.code)
            .putString("source", request.source == null ? "" : request.source)
            .commit();
    }

    private static void clearPendingRequest(Context context) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
            .remove("request_id").remove("kind").remove("code").remove("source").commit();
    }

    private static boolean savePendingFile(Context context, File file) {
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
            .putString("file_path", file.getAbsolutePath()).commit();
    }

    private static File loadPendingFile(Context context) {
        String path = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .getString("file_path", null);
        return path == null || path.isEmpty() ? null : new File(path);
    }

    private static void clearPendingFile(Context context) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
            .remove("file_path").commit();
    }

    private static void writeResultFile(File dir, long requestId, int kind, int outcome, String path) {
        if (dir == null) return;
        String name = Long.toUnsignedString(requestId);
        File target = new File(dir, RESULT_PREFIX + name);
        File temp = new File(dir, RESULT_PREFIX + name + ".tmp-" + System.nanoTime());
        try (FileOutputStream out = new FileOutputStream(temp);
             DataOutputStream data = new DataOutputStream(out)) {
            data.writeInt(kind);
            data.writeInt(outcome);
            if (path != null) data.write(path.getBytes(StandardCharsets.UTF_8));
            data.flush();
            out.getFD().sync();
        } catch (Throwable error) {
            temp.delete();
            return;
        }
        if (!temp.renameTo(target)) temp.delete();
    }

    private static void notifyNative(long requestId, int kind, int outcome, String path) {
        if (!MainActivity.nativeLoaded()) return;
        try {
            QuadNative.pickerResult(requestId, kind, outcome, path);
        } catch (Throwable ignored) {}
    }

    private static boolean publishResult(Activity activity, long requestId, int kind, int outcome, String path) {
        File dir = MainActivity.cacheRoot();
        if (dir == null && activity != null) dir = activity.getCacheDir();
        writeResultFile(dir, requestId, kind, outcome, path);
        notifyNative(requestId, kind, outcome, path);
        return true;
    }

    static void fail(long requestId, int kind) {
        publishResult(null, requestId, kind, ERROR, null);
    }

    // 每个请求只允许一个完成者写入结果并回调；重复或已取消的完成被忽略。
    private static boolean completeRequest(Activity activity, Request req, int outcome, String path) {
        boolean winner = false;
        try {
            File dir = MainActivity.cacheRoot();
            if (dir == null && activity != null) dir = activity.getCacheDir();
            synchronized (LOCK) {
                Request pending = activity == null ? null : loadPendingRequest(activity);
                if (pending == null || pending.id != req.id) return false;
                winner = true;
                // 先落盘结果再清除待处理记录，进程在两者之间被杀也能恢复结果。
                writeResultFile(dir, req.id, req.kind, outcome, path);
                clearPendingRequest(activity);
            }
        } catch (Throwable error) {
            // 持久化辅助失败时仍继续通知 native，避免 pending_transfer 永久等待。
        }
        if (winner) notifyNative(req.id, req.kind, outcome, path);
        return winner;
    }

    private void notifyUser(boolean ok) {
        String text = ok ? (english ? "Copy saved" : "已另存副本")
                         : (english ? "Cannot access this location" : "无法访问此位置");
        activity.runOnUiThread(() -> {
            try {
                Toast.makeText(activity, text, Toast.LENGTH_SHORT).show();
            } catch (Throwable ignored) {}
        });
    }

    private boolean inside(File file) {
        try {
            String path = file.getCanonicalPath();
            for (File root : MainActivity.storageCandidates(activity)) {
                String saves = new File(root, "Saves").getCanonicalPath();
                if (path.equals(saves) || path.startsWith(saves + File.separator)) return true;
            }
            return false;
        } catch (IOException error) {
            return false;
        }
    }

    void show(File directory, boolean en) {
        english = en;
        File[] files = inside(directory) ? directory.listFiles(f -> !f.isHidden() && inside(f)) : null;
        if (files == null) { notifyUser(false); return; }
        Arrays.sort(files, (a, b) -> a.isDirectory() == b.isDirectory()
            ? a.getName().compareToIgnoreCase(b.getName()) : (a.isDirectory() ? -1 : 1));
        String[] labels = new String[files.length];
        for (int i = 0; i < files.length; i++) {
            File file = files[i];
            labels[i] = file.getName() + (file.isDirectory() ? "/" : (en ? "  ·  Save a copy" : "  ·  另存副本"));
        }
        String root = MainActivity.storageRoot(activity).getAbsolutePath();
        String title = directory.getAbsolutePath();
        if (title.startsWith(root + File.separator)) title = title.substring(root.length() + 1);
        AlertDialog.Builder dialog = new AlertDialog.Builder(activity).setTitle(title)
            .setNegativeButton(en ? "Close" : "关闭", null);
        if (files.length == 0) dialog.setMessage(en ? "Empty folder" : "文件夹为空");
        else dialog.setItems(labels, (d, index) -> {
            File file = files[index];
            if (file.isDirectory()) show(file, en);
            else if (inside(file) && file.isFile()) export(file);
        });
        File parent = directory.getParentFile();
        if (parent != null && inside(parent)) {
            dialog.setNeutralButton(en ? "Up" : "上一级", (d, which) -> show(parent, en));
        }
        dialog.show();
    }

    private void export(File file) {
        synchronized (LOCK) {
            if (!savePendingFile(activity, file)) { notifyUser(false); return; }
        }
        Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType(file.getName().endsWith(".png") ? "image/png" : "application/octet-stream")
            .putExtra(Intent.EXTRA_TITLE, file.getName());
        try {
            activity.startActivityForResult(intent, EXPORT);
        } catch (Throwable error) {
            synchronized (LOCK) { clearPendingFile(activity); }
            notifyUser(false);
        }
    }

    void onActivityResult(int request, int result, Intent data) {
        if (request == EXPORT) { finishExport(result, data); return; }
        // Activity 重建或进程重启后，从持久化记录恢复请求并按 requestId 关联本次结果。
        Request req;
        synchronized (LOCK) { req = loadPendingRequest(activity); }
        if (req == null || req.code != request) return;
        Uri uri = result == Activity.RESULT_OK && data != null ? data.getData() : null;
        if (uri == null) {
            completeRequest(activity, req, CANCELLED, null);
            return;
        }
        if (req.kind == KIND_EXPORT) startZipExport(req, uri);
        else if (req.kind == KIND_IMPORT) startZipImport(req, uri);
    }

    private void finishExport(int result, Intent data) {
        File file;
        synchronized (LOCK) {
            file = loadPendingFile(activity);
            clearPendingFile(activity);
        }
        if (result != Activity.RESULT_OK || data == null || data.getData() == null) return;
        if (file == null || !inside(file)) { notifyUser(false); return; }
        final File source = file;
        final Uri uri = data.getData();
        try {
            new Thread(() -> {
                boolean ok = false;
                try (InputStream in = new FileInputStream(source);
                     OutputStream out = activity.getContentResolver().openOutputStream(uri)) {
                    if (out == null) throw new IOException();
                    byte[] buffer = new byte[32768];
                    for (int n; (n = in.read(buffer)) != -1;) out.write(buffer, 0, n);
                    out.flush();
                    ok = true;
                } catch (Throwable error) {
                    ok = false;
                }
                notifyUser(ok);
            }, "SaveCopy").start();
        } catch (Throwable error) {
            notifyUser(false);
        }
    }

    private void startWorker(String name, Request req, Runnable body) {
        try {
            new Thread(body, name).start();
        } catch (Throwable error) {
            completeRequest(activity, req, ERROR, null);
        }
    }

    private void startZipExport(Request req, Uri uri) {
        startWorker("SaveZipExport", req, () -> {
            int outcome = ERROR;
            try {
                File source = req.source == null ? null : new File(req.source);
                if (source == null || !source.isFile()) throw new IOException();
                try (InputStream in = new FileInputStream(source);
                     OutputStream out = activity.getContentResolver().openOutputStream(uri, "wt")) {
                    if (out == null) throw new IOException();
                    byte[] buffer = new byte[32768];
                    for (int n; (n = in.read(buffer)) != -1;) out.write(buffer, 0, n);
                    out.flush();
                }
                outcome = OK;
            } catch (Throwable error) {
                outcome = ERROR;
            }
            completeRequest(activity, req, outcome, null);
        });
    }

    private void startZipImport(Request req, Uri uri) {
        startWorker("SaveZipImport", req, () -> {
            File temp = null;
            int outcome = ERROR;
            String path = null;
            try {
                temp = new File(activity.getCacheDir(),
                    "tideisle-import-" + req.id + "-" + System.nanoTime() + ".zip");
                try (InputStream in = activity.getContentResolver().openInputStream(uri);
                     OutputStream out = new FileOutputStream(temp)) {
                    if (in == null) throw new IOException();
                    byte[] buffer = new byte[32768];
                    long total = 0;
                    for (int n; (n = in.read(buffer)) != -1;) {
                        total += n;
                        if (total > MAX_ZIP) throw new IOException("Archive too large");
                        out.write(buffer, 0, n);
                    }
                    out.flush();
                }
                outcome = OK;
                path = temp.getAbsolutePath();
            } catch (Throwable error) {
                outcome = ERROR;
                path = null;
            }
            if (outcome != OK && temp != null) temp.delete();
            if (!completeRequest(activity, req, outcome, path) && path != null) {
                new File(path).delete();
            }
        });
    }

    void pickImport(long requestId, boolean en) {
        english = en;
        Request req = new Request(requestId, KIND_IMPORT, null,
            requestCode(requestId, KIND_IMPORT));
        boolean saved;
        synchronized (LOCK) { saved = savePendingRequest(activity, req); }
        if (!saved) {
            publishResult(activity, req.id, req.kind, ERROR, null);
            return;
        }
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("*/*");
        try {
            activity.startActivityForResult(intent, req.code);
        } catch (Throwable error) {
            completeRequest(activity, req, ERROR, null);
        }
    }

    void pickExport(long requestId, File source, String name, boolean en) {
        english = en;
        if (source == null || !source.isFile()) {
            publishResult(activity, requestId, KIND_EXPORT, ERROR, null);
            return;
        }
        Request req = new Request(requestId, KIND_EXPORT, source.getAbsolutePath(),
            requestCode(requestId, KIND_EXPORT));
        boolean saved;
        synchronized (LOCK) { saved = savePendingRequest(activity, req); }
        if (!saved) {
            publishResult(activity, req.id, req.kind, ERROR, null);
            return;
        }
        Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("application/zip")
            .putExtra(Intent.EXTRA_TITLE, name);
        try {
            activity.startActivityForResult(intent, req.code);
        } catch (Throwable error) {
            completeRequest(activity, req, ERROR, null);
        }
    }

    // Rust 超时后调用，仅清理仍在等待的同一请求；结果由 Rust 侧超时逻辑负责。
    void cancel(long requestId) {
        synchronized (LOCK) {
            Request pending = loadPendingRequest(activity);
            if (pending != null && pending.id == requestId) clearPendingRequest(activity);
        }
    }

    // Activity 真正销毁退出时取消未完成请求；重建/进程被杀时保留状态供恢复。
    void onHostDestroy(boolean finishing) {
        if (!finishing) return;
        Request req;
        synchronized (LOCK) { req = loadPendingRequest(activity); }
        if (req != null) completeRequest(activity, req, CANCELLED, null);
        synchronized (LOCK) { clearPendingFile(activity); }
    }
}