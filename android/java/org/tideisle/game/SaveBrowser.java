package org.tideisle.game;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.widget.Toast;
import java.io.*;
import java.util.Arrays;
import quad_native.QuadNative;

/**
 * 存档位于应用外部文件目录（Android/data/<包名>/files/Saves），文件管理器可直接查看。
 * 应用内只浏览 Saves；整岛 ZIP 的导入导出通过系统文档选择器完成，无需存储权限。
 */
final class SaveBrowser {
    static final int EXPORT = 817;
    static final int EXPORT_ZIP = 818;
    static final int IMPORT_ZIP = 819;
    static final int KIND_IMPORT = 0;
    static final int KIND_EXPORT = 1;
    static final int CANCELLED = 0;
    static final int OK = 1;
    static final int ERROR = 2;
    private static final long MAX_ZIP = 160L * 1024 * 1024;

    private final Activity activity;
    private File pending;
    private File zipSource;
    private int zipKind = -1;
    private boolean english;

    SaveBrowser(Activity activity) { this.activity = activity; }

    static void report(int kind, int outcome, String path) {
        QuadNative.pickerResult(kind, outcome, path);
    }

    private void notifyUser(boolean ok) {
        String text = ok ? (english ? "Copy saved" : "已另存副本")
                         : (english ? "Cannot access this location" : "无法访问此位置");
        activity.runOnUiThread(() -> Toast.makeText(activity, text, Toast.LENGTH_SHORT).show());
    }
    private boolean inside(File file) {
        try {
            String saves = new File(MainActivity.storageRoot(activity), "Saves").getCanonicalPath();
            String path = file.getCanonicalPath();
            return path.equals(saves) || path.startsWith(saves + File.separator);
        } catch (IOException error) { return false; }
    }
    void show(File directory, boolean en) {
        english = en;
        File[] files = inside(directory) ? directory.listFiles(f -> !f.isHidden() && inside(f)) : null;
        if (files == null) { notifyUser(false); return; }
        Arrays.sort(files, (a,b) -> a.isDirectory() == b.isDirectory()
            ? a.getName().compareToIgnoreCase(b.getName()) : (a.isDirectory() ? -1 : 1));
        String[] labels = new String[files.length];
        for (int i = 0; i < files.length; i++) {
            File file = files[i];
            labels[i] = file.getName() + (file.isDirectory() ? "/" : (en ? "  ·  Save a copy" : "  ·  另存副本"));
        }
        String root = MainActivity.storageRoot(activity).getAbsolutePath();
        String title = directory.getAbsolutePath().substring(root.length() + 1);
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
        pending = file;
        Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType(file.getName().endsWith(".png") ? "image/png" : "application/octet-stream")
            .putExtra(Intent.EXTRA_TITLE, file.getName());
        try { activity.startActivityForResult(intent, EXPORT); }
        catch (ActivityNotFoundException e) { pending = null; notifyUser(false); }
    }
    void onActivityResult(int request, int result, Intent data) {
        if (request == EXPORT) finishExport(result, data);
        else if (request == EXPORT_ZIP || request == IMPORT_ZIP) finishZip(request, result, data);
    }
    private void finishExport(int result, Intent data) {
        File file = pending;
        pending = null;
        if (result != Activity.RESULT_OK || data == null || data.getData() == null) return;
        if (file == null || !inside(file)) { notifyUser(false); return; }
        Uri uri = data.getData();
        new Thread(() -> {
            try (InputStream in = new FileInputStream(file);
                 OutputStream out = activity.getContentResolver().openOutputStream(uri)) {
                if (out == null) throw new IOException();
                byte[] buf = new byte[32768];
                for (int n; (n = in.read(buf)) != -1;) out.write(buf, 0, n);
            } catch (IOException | SecurityException error) { notifyUser(false); return; }
            notifyUser(true);
        }, "SaveCopy").start();
    }
    void pickImport(boolean en) {
        english = en;
        if (zipKind >= 0) { report(KIND_IMPORT, ERROR, null); return; }
        zipKind = KIND_IMPORT;
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("*/*");
        try { activity.startActivityForResult(intent, IMPORT_ZIP); }
        catch (ActivityNotFoundException | SecurityException error) {
            zipKind = -1;
            report(KIND_IMPORT, ERROR, null);
        }
    }
    void pickExport(File source, String name, boolean en) {
        english = en;
        if (zipKind >= 0 || source == null || !source.isFile()) {
            report(KIND_EXPORT, ERROR, null);
            return;
        }
        zipKind = KIND_EXPORT;
        zipSource = source;
        Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("application/zip")
            .putExtra(Intent.EXTRA_TITLE, name);
        try { activity.startActivityForResult(intent, EXPORT_ZIP); }
        catch (ActivityNotFoundException | SecurityException error) {
            zipKind = -1;
            zipSource = null;
            report(KIND_EXPORT, ERROR, null);
        }
    }
    private void finishZip(int request, int result, Intent data) {
        int kind = zipKind;
        zipKind = -1;
        File source = zipSource;
        zipSource = null;
        if (kind < 0) return;
        Uri uri = result == Activity.RESULT_OK && data != null ? data.getData() : null;
        if (uri == null) { report(kind, CANCELLED, null); return; }
        if (request == EXPORT_ZIP) {
            if (source == null || !source.isFile()) { report(kind, ERROR, null); return; }
            new Thread(() -> {
                boolean ok = false;
                try (InputStream in = new FileInputStream(source);
                     OutputStream out = activity.getContentResolver().openOutputStream(uri, "wt")) {
                    if (out == null) throw new IOException();
                    byte[] buffer = new byte[32768];
                    for (int n; (n = in.read(buffer)) != -1;) out.write(buffer, 0, n);
                    ok = true;
                } catch (IOException | SecurityException error) {
                    ok = false;
                }
                report(kind, ok ? OK : ERROR, null);
            }, "SaveZipExport").start();
        } else {
            new Thread(() -> {
                File temp = new File(activity.getCacheDir(),
                    "tideisle-import-" + System.nanoTime() + ".zip");
                boolean ok = false;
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
                    ok = true;
                } catch (IOException | SecurityException error) {
                    ok = false;
                }
                if (ok) report(kind, OK, temp.getAbsolutePath());
                else {
                    temp.delete();
                    report(kind, ERROR, null);
                }
            }, "SaveZipImport").start();
        }
    }
}