package com.wh0ba.pitterpat_android;

import android.content.Context;
import android.hardware.input.InputManager;
import android.os.Build;

/** User preference plus Android's untrusted-overlay obscuring limit. */
final class OverlayOpacity {
    static final String KEY="pet_opacity";
    static final int MIN=20, MAX=100, DEFAULT=100;
    static final float HEAD_ALPHA=.01f;
    private OverlayOpacity() {}
    static float requested(int percent) {
        return Math.max(MIN,Math.min(MAX,percent))*.01f;
    }
    static float maximum(Context context) {
        if(Build.VERSION.SDK_INT<31) return 1f;
        try {
            InputManager manager=context.getSystemService(InputManager.class);
            if(manager!=null) {
                float value=manager.getMaximumObscuringOpacityForTouch();
                if(Float.isFinite(value) && value>=0 && value<=1) return value;
            }
        } catch(RuntimeException ignored) { }
        return .8f;
    }
    static float effective(int percent,boolean restricted,boolean passive,boolean head,float maximum) {
        float want=requested(percent);
        if(!restricted || !passive) return want;
        // Keep the composition under the OS maximum, even where the small
        // transparent head input window covers the passive artwork.
        float other=head?HEAD_ALPHA:0f;
        float cap=Math.max(0,Math.min(1,(maximum-other)/(1-other)-.0001f));
        return Math.min(want,cap);
    }
}
