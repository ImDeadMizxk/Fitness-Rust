package com.evan.ejercicios;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Matrix;
import android.graphics.drawable.GradientDrawable;
import android.media.ExifInterface;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.MediaStore;
import android.text.InputFilter;
import android.text.InputType;
import android.util.TypedValue;
import android.view.Window;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;

public class MainActivity extends NativeActivity {
    private static final int REQ_PERM_GALERIA = 1001;
    private static final int REQ_PICK_GALERIA = 1002;

    private static final String PERM_READ_MEDIA_IMAGES = "android.permission.READ_MEDIA_IMAGES";
    private static final String PERM_READ_MEDIA_VISUAL_USER_SELECTED = "android.permission.READ_MEDIA_VISUAL_USER_SELECTED";
    private static final String PERM_READ_EXTERNAL_STORAGE = "android.permission.READ_EXTERNAL_STORAGE";

    private static final String FILE_TMP = "picked_avatar_tmp.jpg";
    private static final String FILE_READY = "picked_avatar_ready.jpg";
    private static final String FILE_ERR = "picked_avatar.err";
    private static final String FILE_TXT_TMP = "picked_text_tmp.txt";
    private static final String FILE_TXT_READY = "picked_text_ready.txt";
    private static final int MAX_DIM_PREVIEW = 1024;

    private AlertDialog activeTextDialog = null;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        try {
            if (getWindow() != null) {
                getWindow().setStatusBarColor(0xFF1E2025);
                getWindow().setNavigationBarColor(0xFF1E2025);
            }
        } catch (Throwable ignored) {
        }
    }

    private int dp(int v) {
        return (int) TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP,
                v,
                getResources().getDisplayMetrics()
        );
    }

    // Llamado desde Rust vía JNI: abre un cuadro nativo oscuro con el teclado real del teléfono
    public void solicitarTextoNativo(String titulo, String hint, String actual, String tag) {
        final String fTitulo = titulo != null ? titulo : "Escribir texto";
        final String fHint = hint != null ? hint : "";
        final String fActual = actual != null ? actual : "";
        final String fTag = tag != null ? tag : "";

        runOnUiThread(() -> {
            try {
                if (activeTextDialog != null && activeTextDialog.isShowing()) {
                    activeTextDialog.dismiss();
                }

                LinearLayout root = new LinearLayout(this);
                root.setOrientation(LinearLayout.VERTICAL);
                root.setPadding(dp(20), dp(18), dp(20), dp(6));

                TextView titleView = new TextView(this);
                titleView.setText(fTitulo);
                titleView.setTextColor(0xFFF2F3F6);
                titleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 17);
                titleView.setTypeface(null, android.graphics.Typeface.BOLD);
                titleView.setPadding(0, 0, 0, dp(12));
                root.addView(titleView);

                final EditText edit = new EditText(this);
                edit.setText(fActual);
                edit.setHint(fHint);
                edit.setTextColor(0xFFF2F3F6);
                edit.setHintTextColor(0xFF8A909E);
                edit.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
                edit.setSingleLine(true);
                edit.setImeOptions(EditorInfo.IME_ACTION_DONE);
                edit.setFilters(new InputFilter[]{new InputFilter.LengthFilter(42)});
                boolean esNombre = fTag.contains("nombre");
                int flags = esNombre
                        ? (InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_WORDS)
                        : (InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
                edit.setInputType(flags);

                GradientDrawable inputBg = new GradientDrawable();
                inputBg.setColor(0xFF1E2025);
                inputBg.setCornerRadius(dp(14));
                inputBg.setStroke(dp(1), 0xFF454954);
                edit.setBackground(inputBg);
                edit.setPadding(dp(14), dp(12), dp(14), dp(12));
                edit.setSelection(edit.getText().length());
                root.addView(edit);

                AlertDialog.Builder builder = new AlertDialog.Builder(
                        this,
                        android.R.style.Theme_DeviceDefault_Dialog_Alert
                );
                builder.setView(root);
                builder.setPositiveButton("Aceptar", (d, which) -> {
                    String val = edit.getText() != null ? edit.getText().toString() : "";
                    guardarTextoResultado(fTag, val);
                });
                builder.setNegativeButton("Cancelar", (d, which) -> d.dismiss());

                final AlertDialog dialog = builder.create();
                activeTextDialog = dialog;

                dialog.setOnShowListener(di -> {
                    try {
                        Window w = dialog.getWindow();
                        if (w != null) {
                            GradientDrawable cardBg = new GradientDrawable();
                            cardBg.setColor(0xFF282B33);
                            cardBg.setCornerRadius(dp(20));
                            cardBg.setStroke(dp(1), 0xFF444854);
                            w.setBackgroundDrawable(cardBg);
                            w.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE);
                        }
                        Button pos = dialog.getButton(AlertDialog.BUTTON_POSITIVE);
                        Button neg = dialog.getButton(AlertDialog.BUTTON_NEGATIVE);
                        if (pos != null) {
                            pos.setTextColor(0xFFF0A67D);
                            pos.setAllCaps(false);
                            pos.setTypeface(null, android.graphics.Typeface.BOLD);
                        }
                        if (neg != null) {
                            neg.setTextColor(0xFFAEB3BE);
                            neg.setAllCaps(false);
                        }
                        edit.requestFocus();
                        edit.postDelayed(() -> {
                            try {
                                InputMethodManager imm = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
                                if (imm != null) {
                                    imm.showSoftInput(edit, InputMethodManager.SHOW_IMPLICIT);
                                }
                            } catch (Throwable ignored) {
                            }
                        }, 120);
                    } catch (Throwable ignored) {
                    }
                });

                edit.setOnEditorActionListener((v, actionId, event) -> {
                    if (actionId == EditorInfo.IME_ACTION_DONE) {
                        String val = edit.getText() != null ? edit.getText().toString() : "";
                        guardarTextoResultado(fTag, val);
                        dialog.dismiss();
                        return true;
                    }
                    return false;
                });

                dialog.show();
            } catch (Throwable ignored) {
            }
        });
    }

    private void guardarTextoResultado(String tag, String texto) {
        try {
            String safeTag = tag.replace('\n', ' ').replace('\r', ' ').trim();
            String safeTxt = texto.replace('\n', ' ').replace('\r', ' ');
            File dir = getFilesDir();
            File tmp = new File(dir, FILE_TXT_TMP);
            File ready = new File(dir, FILE_TXT_READY);
            try (FileOutputStream out = new FileOutputStream(tmp)) {
                out.write((safeTag + "\n" + safeTxt).getBytes(StandardCharsets.UTF_8));
                out.flush();
            }
            if (ready.exists()) {
                //noinspection ResultOfMethodCallIgnored
                ready.delete();
            }
            //noinspection ResultOfMethodCallIgnored
            tmp.renameTo(ready);
        } catch (Throwable ignored) {
        }
    }

    // Llamado desde Rust vía JNI al tocar "Elegir de galería" o el avatar
    public void solicitarGaleria() {
        runOnUiThread(() -> {
            limpiarArchivo(FILE_ERR);

            if (Build.VERSION.SDK_INT >= 33) {
                boolean tieneImagenes = checkSelfPermission(PERM_READ_MEDIA_IMAGES) == PackageManager.PERMISSION_GRANTED;
                boolean tieneSeleccion = Build.VERSION.SDK_INT >= 34
                        && checkSelfPermission(PERM_READ_MEDIA_VISUAL_USER_SELECTED) == PackageManager.PERMISSION_GRANTED;

                if (tieneImagenes || tieneSeleccion) {
                    abrirSelectorGaleria();
                } else {
                    String[] perms = Build.VERSION.SDK_INT >= 34
                            ? new String[]{PERM_READ_MEDIA_IMAGES, PERM_READ_MEDIA_VISUAL_USER_SELECTED}
                            : new String[]{PERM_READ_MEDIA_IMAGES};
                    requestPermissions(perms, REQ_PERM_GALERIA);
                }
            } else {
                if (checkSelfPermission(PERM_READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED) {
                    abrirSelectorGaleria();
                } else {
                    requestPermissions(new String[]{PERM_READ_EXTERNAL_STORAGE}, REQ_PERM_GALERIA);
                }
            }
        });
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQ_PERM_GALERIA) {
            boolean concedido = false;
            if (grantResults != null) {
                for (int r : grantResults) {
                    if (r == PackageManager.PERMISSION_GRANTED) {
                        concedido = true;
                        break;
                    }
                }
            }
            if (concedido) {
                abrirSelectorGaleria();
            } else {
                escribirError("Permiso de galería denegado. Actívalo en Ajustes → Apps → Fitness Glass → Permisos.");
            }
        }
    }

    private void abrirSelectorGaleria() {
        try {
            Intent pick = new Intent(Intent.ACTION_PICK);
            pick.setDataAndType(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, "image/*");
            startActivityForResult(pick, REQ_PICK_GALERIA);
        } catch (Throwable t1) {
            try {
                Intent get = new Intent(Intent.ACTION_GET_CONTENT);
                get.setType("image/*");
                get.addCategory(Intent.CATEGORY_OPENABLE);
                startActivityForResult(Intent.createChooser(get, "Elegir foto de perfil"), REQ_PICK_GALERIA);
            } catch (Throwable t2) {
                escribirError("No se encontró ninguna app de galería en este dispositivo.");
            }
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == REQ_PICK_GALERIA && resultCode == Activity.RESULT_OK && data != null) {
            final Uri uri = data.getData();
            if (uri != null) {
                new Thread(() -> procesarUri(uri)).start();
            }
        }
    }

    private void procesarUri(Uri uri) {
        Bitmap decoded = null;
        Bitmap rotated = null;
        Bitmap scaled = null;
        try {
            BitmapFactory.Options bounds = new BitmapFactory.Options();
            bounds.inJustDecodeBounds = true;
            try (InputStream in = getContentResolver().openInputStream(uri)) {
                if (in == null) {
                    escribirError("No se pudo abrir la imagen seleccionada.");
                    return;
                }
                BitmapFactory.decodeStream(in, null, bounds);
            }

            if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
                escribirError("El archivo seleccionado no es una imagen válida.");
                return;
            }

            int sample = 1;
            int maxSrc = Math.max(bounds.outWidth, bounds.outHeight);
            while (maxSrc / (sample * 2) >= MAX_DIM_PREVIEW) {
                sample *= 2;
            }

            BitmapFactory.Options opts = new BitmapFactory.Options();
            opts.inSampleSize = sample;
            opts.inPreferredConfig = Bitmap.Config.ARGB_8888;
            try (InputStream in = getContentResolver().openInputStream(uri)) {
                if (in == null) {
                    escribirError("No se pudo leer la imagen seleccionada.");
                    return;
                }
                decoded = BitmapFactory.decodeStream(in, null, opts);
            }

            if (decoded == null) {
                escribirError("No se pudo decodificar la imagen.");
                return;
            }

            Matrix matrix = obtenerMatrizExif(uri);
            if (matrix != null && !matrix.isIdentity()) {
                rotated = Bitmap.createBitmap(decoded, 0, 0, decoded.getWidth(), decoded.getHeight(), matrix, true);
            } else {
                rotated = decoded;
            }

            int rw = rotated.getWidth();
            int rh = rotated.getHeight();
            int maxRot = Math.max(rw, rh);
            if (maxRot > MAX_DIM_PREVIEW) {
                float factor = (float) MAX_DIM_PREVIEW / (float) maxRot;
                int nw = Math.max(1, Math.round(rw * factor));
                int nh = Math.max(1, Math.round(rh * factor));
                scaled = Bitmap.createScaledBitmap(rotated, nw, nh, true);
            } else {
                scaled = rotated;
            }

            File dir = getFilesDir();
            File tmp = new File(dir, FILE_TMP);
            File ready = new File(dir, FILE_READY);
            try (FileOutputStream out = new FileOutputStream(tmp)) {
                if (!scaled.compress(Bitmap.CompressFormat.JPEG, 92, out)) {
                    escribirError("No se pudo preparar la foto para recorte.");
                    return;
                }
                out.flush();
            }

            if (ready.exists()) {
                //noinspection ResultOfMethodCallIgnored
                ready.delete();
            }
            if (!tmp.renameTo(ready)) {
                escribirError("No se pudo guardar temporalmente la foto.");
            }
        } catch (Throwable e) {
            escribirError("Error procesando foto: " + e.getMessage());
        } finally {
            if (scaled != null && scaled != rotated && scaled != decoded && !scaled.isRecycled()) {
                scaled.recycle();
            }
            if (rotated != null && rotated != decoded && !rotated.isRecycled()) {
                rotated.recycle();
            }
            if (decoded != null && !decoded.isRecycled()) {
                decoded.recycle();
            }
        }
    }

    private Matrix obtenerMatrizExif(Uri uri) {
        Matrix m = new Matrix();
        try (InputStream in = getContentResolver().openInputStream(uri)) {
            if (in == null) {
                return m;
            }
            ExifInterface exif = new ExifInterface(in);
            int ori = exif.getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL);
            switch (ori) {
                case ExifInterface.ORIENTATION_ROTATE_90:
                    m.postRotate(90f);
                    break;
                case ExifInterface.ORIENTATION_ROTATE_180:
                    m.postRotate(180f);
                    break;
                case ExifInterface.ORIENTATION_ROTATE_270:
                    m.postRotate(270f);
                    break;
                case ExifInterface.ORIENTATION_FLIP_HORIZONTAL:
                    m.postScale(-1f, 1f);
                    break;
                case ExifInterface.ORIENTATION_FLIP_VERTICAL:
                    m.postScale(1f, -1f);
                    break;
                case ExifInterface.ORIENTATION_TRANSPOSE:
                    m.postRotate(90f);
                    m.postScale(-1f, 1f);
                    break;
                case ExifInterface.ORIENTATION_TRANSVERSE:
                    m.postRotate(270f);
                    m.postScale(-1f, 1f);
                    break;
                default:
                    break;
            }
        } catch (Throwable ignored) {
        }
        return m;
    }

    private void escribirError(String msg) {
        try {
            File f = new File(getFilesDir(), FILE_ERR);
            try (FileOutputStream out = new FileOutputStream(f)) {
                out.write(msg.getBytes(StandardCharsets.UTF_8));
                out.flush();
            }
        } catch (Throwable ignored) {
        }
    }

    private void limpiarArchivo(String name) {
        try {
            File f = new File(getFilesDir(), name);
            if (f.exists()) {
                //noinspection ResultOfMethodCallIgnored
                f.delete();
            }
        } catch (Throwable ignored) {
        }
    }
}
