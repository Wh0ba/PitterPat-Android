package com.wh0ba.pitterpat_android;

import java.util.Random;

/** UI-independent randomized waypoints, in screen pixels and monotonic milliseconds. */
final class Roam {
    static final String ENABLED="double_tap_roaming", SECONDS="roaming_seconds";
    static final int DEFAULT_SECONDS=30, MIN_SECONDS=5, MAX_SECONDS=300;
    private final Random random;
    private long end, changeAt;
    float targetX, targetY;
    private boolean active, hasTarget;
    Roam(Random random) { this.random=random; }
    static int seconds(int value) { return Math.max(MIN_SECONDS,Math.min(MAX_SECONDS,value)); }
    void start(long now,int seconds) {
        end=now+1000L*seconds(seconds);
        changeAt=now;
        hasTarget=false;
        active=true;
    }
    boolean active() { return active; }
    void stop() { active=false; hasTarget=false; }
    long remaining(long now) { return active?Math.max(0,end-now):0; }
    /** Returns true if a fresh destination should be sent to the animated engine. */
    boolean update(long now,float x,float y,float left,float top,float right,float bottom,float unit) {
        if(!active || now>=end) { stop(); return false; }
        if(hasTarget && now<changeAt && targetX>=left && targetX<=right && targetY>=top && targetY<=bottom
                && Math.hypot(targetX-x,targetY-y)>Math.max(4f,unit*1.25f)) return false;
        right=Math.max(left,right); bottom=Math.max(top,bottom);
        float best=-1, bx=left, by=top;
        float minDistance=Math.min(unit*2.8f,(float)Math.hypot(right-left,bottom-top)*.55f);
        // Rejection sampling favors a meaningful walk; a tiny viewport still gets a valid point.
        for(int i=0;i<16;i++) {
            float px=left+random.nextFloat()*(right-left), py=top+random.nextFloat()*(bottom-top);
            float d=(float)Math.hypot(px-x,py-y);
            if(d>best) { best=d; bx=px; by=py; }
            if(d>=minDistance && (!hasTarget || Math.hypot(px-targetX,py-targetY)>=Math.min(unit,right-left+bottom-top)*.5f)) {
                bx=px; by=py; break;
            }
        }
        targetX=bx; targetY=by; hasTarget=true;
        // If an animal naps, gets stuck or is slow, choose a different destination later.
        changeAt=now+3500+random.nextInt(3001);
        return true;
    }
    /** Two short, nearby completed taps; holds, drags and cancelled touches reset the pair. */
    static final class DoubleTap {
        private long lastUp=-1;
        private float lastX,lastY;
        void reset() { lastUp=-1; }
        boolean tap(long down,long up,float x,float y,int timeout,int slop) {
            if(up<down || up-down>timeout) { reset(); return false; }
            boolean second=lastUp>=0 && down>=lastUp && down-lastUp<=timeout
                && Math.hypot(x-lastX,y-lastY)<=slop;
            if(second) { reset(); return true; }
            lastUp=up; lastX=x; lastY=y;
            return false;
        }
    }
}
