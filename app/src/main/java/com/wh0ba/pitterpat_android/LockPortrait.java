package com.wh0ba.pitterpat_android;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import java.io.InputStream;
import java.io.IOException;

/** Use the offline species portrait if the lock screen suppresses floating windows. */
final class LockPortrait {
    static Bitmap get(Context context) {
        int index=SpeciesChoice.selected(context.getSharedPreferences("pet",0));
        try(InputStream stream=context.getAssets().open("portraits/"+index+".png")) {
            return BitmapFactory.decodeStream(stream);
        } catch(IOException e) { return null; }
    }
}
