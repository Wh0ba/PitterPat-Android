package com.wh0ba.pitterpat_android;

import android.media.*;
import android.os.Handler;

final class Voice {
    private final Handler handler = new Handler(android.os.Looper.getMainLooper());
    private AudioTrack track;
    private final Runnable done = this::stop;
    void play(short[] data, int count) {
        if (count<=0 || count>data.length) return;
        stop();
        try {
            track = new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
                .setAudioFormat(new AudioFormat.Builder().setSampleRate(22050)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT).setChannelMask(AudioFormat.CHANNEL_OUT_MONO).build())
                .setBufferSizeInBytes(count*2).setTransferMode(AudioTrack.MODE_STATIC).build();
            if (track.write(data,0,count) == count) track.play();
            handler.postDelayed(done,250L+count*1000L/22050);
        } catch (RuntimeException unavailable) { stop(); }
    }
    void stop() {
        handler.removeCallbacks(done);
        if (track!=null) { track.release(); track=null; }
    }
}
