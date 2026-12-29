package com.wh0ba.pitterpat_android;

import java.util.HashSet;
import java.util.Random;
import java.util.Set;

public final class RoamCheck {
    private static void check(boolean result,String message) {
        if(!result) throw new AssertionError(message);
    }
    public static void main(String[] args) {
        Roam roam=new Roam(new Random(341));
        check(Roam.seconds(0)==5 && Roam.seconds(999)==300,"duration clamp");
        roam.start(1000,30);
        check(roam.remaining(1000)==30000,"configured start duration");
        Set<String> destinations=new HashSet<>();
        float x=160,y=360;
        for(int i=0;i<100;i++) {
            check(roam.update(1100+i,x,y,50,100,350,650,70),"arrival selects new waypoint");
            check(roam.targetX>=50 && roam.targetX<=350 && roam.targetY>=100 && roam.targetY<=650,"safe bounds");
            destinations.add(roam.targetX+","+roam.targetY);
            x=roam.targetX; y=roam.targetY;
        }
        check(destinations.size()>95,"random waypoints, not fixed route");
        check(!roam.update(31000,x,y,50,100,350,650,70) && !roam.active(),"exact timeout");
        roam.start(50000,15);
        check(roam.update(50000,0,0,50,100,350,650,20),"initial waypoint");
        check(!roam.update(50100,0,0,50,100,350,650,20),"don't chase a new point on every tick");
        check(roam.update(57000,0,0,50,100,350,650,20),"stalled destination retargeted");
        roam.stop();
        check(!roam.update(58000,x,y,0,0,1,1,500),"cancel remains stopped");
        roam.start(100000,7);
        check(roam.update(100000,1,1,1,1,1,1,500) && roam.targetX==1 && roam.targetY==1,"tiny area");
        Roam.DoubleTap taps=new Roam.DoubleTap();
        check(!taps.tap(0,60,20,20,300,60),"one tap");
        check(taps.tap(160,220,21,22,300,60),"nearby double tap");
        check(!taps.tap(300,360,20,20,300,60),"triple tap doesn't re-trigger");
        check(!taps.tap(800,860,20,20,300,60),"gap");
        check(!taps.tap(900,960,120,120,300,60),"distant taps");
        check(!taps.tap(1000,1500,120,120,300,60),"hold invalidates pair");
        check(!taps.tap(1600,1650,120,120,300,60),"after hold");
        taps.reset();
        check(!taps.tap(1700,1750,120,120,300,60),"after cancelled gesture");
        System.out.println("Roam checks passed: duration, 100 random safe waypoints, stall, stop, tiny viewport, tap timing/distance/reset.");
    }
}
