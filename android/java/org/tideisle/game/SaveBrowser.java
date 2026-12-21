package org.tideisle.game;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.widget.Toast;
import java.io.*;
import java.util.Arrays;

/** Android 的应用私有目录无法交给外部文件管理器。只浏览 Saves，通过系统选择器复制单个文件。 */
final class SaveBrowser {
    static final int EXPORT = 817;
    private final Activity activity;
    private File pending;
    private boolean english;

    SaveBrowser(Activity activity) { this.activity = activity; }

    private void notifyUser(boolean ok) {
        String text = ok ? (english ? "Copy saved" : "已另存副本")
                         : (english ? "Cannot access this location" : "无法访问此位置");
        activity.runOnUiThread(() -> Toast.makeText(activity, text, Toast.LENGTH_SHORT).show());
    }
    private boolean inside(File file) {
        try {
            String saves = new File(activity.getFilesDir(), "Saves").getCanonicalPath();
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
        String title = directory.getAbsolutePath().substring(activity.getFilesDir().getAbsolutePath().length() + 1);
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
    void finishExport(int result, Intent data) {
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
}
