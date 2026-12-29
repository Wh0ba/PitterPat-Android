package com.wh0ba.pitterpat_android;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.os.SystemClock;
import android.view.View;

/** Small illustrated drop targets. The picnic can also be drawn behind the resting pet. */
final class PicnicView extends View {
    static final String TABLE_SIZE="picnic_table_size", HOUSE_SIZE="picnic_house_size";
    static final int TABLE_MIN=36, TABLE_DEFAULT=76, TABLE_MAX=144;
    static final int HOUSE_MIN=28, HOUSE_DEFAULT=56, HOUSE_MAX=112;
    static int widthDp(boolean house,int value) {
        return Math.max(house?HOUSE_MIN:TABLE_MIN,Math.min(house?HOUSE_MAX:TABLE_MAX,value));
    }
    static int heightForWidth(boolean house,int width) {
        return Math.max(1,Math.round(width*84f/(house?80f:108f)));
    }
    private static final int INK=0xff533626, CREAM=0xfffff6dc, SUN=0xffffc548;
    private static final int OAK=0xffbb693b, HONEY=0xffeda555, PINE=0xff215948;
    private static final int LEAF=0xff70b961, RED=0xffde4a44;
    private final boolean house;
    private final Paint ink=new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path=new Path();
    private boolean hot, eating;
    private int food=4;
    private long biteTime=-1000, dropTime=-1;
    private int dropped;

    PicnicView(Context context,boolean house) {
        super(context);
        this.house=house;
        ink.setStrokeJoin(Paint.Join.ROUND);
        ink.setStrokeCap(Paint.Cap.ROUND);
        setContentDescription(house?"House, drop to hide":"Picnic table, drop to feed");
    }

    void highlight(boolean active) {
        if(hot==active) return;
        hot=active;
        invalidate();
    }

    void setMeal(boolean eating,int bitesLeft) {
        int next=Math.max(0,Math.min(4,bitesLeft));
        if(next<food && (this.eating || eating)) biteTime=SystemClock.uptimeMillis();
        else if(next>food) biteTime=-1000;
        this.eating=eating;
        food=next;
        invalidate();
    }

    void dropMeal() {
        if(food<=0) return;
        dropped=food;
        food=0;
        eating=false;
        biteTime=-1000;
        dropTime=SystemClock.uptimeMillis();
        invalidate();
    }

    @Override protected void onDraw(Canvas canvas) {
        int saved=canvas.save();
        canvas.scale(getWidth()/(house?80f:108f),getHeight()/84f);
        drawScene(canvas);
        canvas.restoreToCount(saved);
    }

    // Coordinates are in a 108 x 84 artboard (80 x 84 for the house).
    void drawScene(Canvas c) {
        long now=SystemClock.uptimeMillis();
        float pulse=(float)Math.sin((now%1200)*Math.PI/600);
        float bite=(now-biteTime)/760f;
        int saved=c.save();
        float mid=house?40:54;
        if(hot) {
            float grow=1.018f+.012f*pulse;
            c.scale(grow,grow,mid,44);
        }
        int rim=hot?SUN:CREAM;
        if(house) cabin(c,rim);
        else table(c,rim,bite);
        if(hot) {
            sparkle(c,house?12:14,19+2*pulse,4+pulse);
            sparkle(c,house?70:94,12-2*pulse,4-pulse);
        }
        c.restoreToCount(saved);
        // Embedded scenes are redrawn by the pet frame clock.
        if(isAttachedToWindow() && (hot || bite<1)) postInvalidateDelayed(32);
    }

    private void fill(int color) {
        ink.setStyle(Paint.Style.FILL);
        ink.setColor(color);
    }
    private void line(Canvas c,float x,float y,float u,float v,float w,int color) {
        fill(color); ink.setStrokeWidth(w);
        c.drawLine(x,y,u,v,ink);
    }
    private void box(Canvas c,float l,float t,float r,float b,float radius,int color) {
        fill(color); c.drawRoundRect(l,t,r,b,radius,radius,ink);
    }
    private void oval(Canvas c,float l,float t,float r,float b,int color) {
        fill(color); c.drawOval(l,t,r,b,ink);
    }
    private void dot(Canvas c,float x,float y,float r,int color) {
        fill(color); c.drawCircle(x,y,r,ink);
    }
    private void border(Canvas c,float width,int color) {
        fill(color);
        ink.setStrokeWidth(width); ink.setStyle(Paint.Style.STROKE);
        c.drawPath(path,ink);
    }
    private void solid(Canvas c,int color) {
        fill(color); c.drawPath(path,ink);
    }
    private void sparkle(Canvas c,float x,float y,float r) {
        path.rewind();
        path.moveTo(x,y-r*1.4f); path.lineTo(x+r*.38f,y-r*.32f);
        path.lineTo(x+r,y); path.lineTo(x+r*.38f,y+r*.32f);
        path.lineTo(x,y+r*1.4f); path.lineTo(x-r*.38f,y+r*.32f);
        path.lineTo(x-r,y); path.lineTo(x-r*.38f,y-r*.32f); path.close();
        border(c,2,CREAM); solid(c,SUN);
    }
    private void heart(Canvas c,float x,float y,float size,int edge) {
        int saved=c.save(); c.translate(x,y); c.scale(size,size);
        path.rewind(); path.moveTo(0,5);
        path.cubicTo(-10,-2,-3,-8,0,-3);
        path.cubicTo(3,-8,10,-2,0,5); path.close();
        border(c,2,edge); solid(c,RED);
        dot(c,-2.8f,-2,1,0xffffb69b);
        c.restoreToCount(saved);
    }

    private void cabin(Canvas c,int rim) {
        oval(c,5,65,75,81,0x46000000);
        box(c,10,31,70,76,5,rim);
        box(c,51,10,66,34,3,rim);
        box(c,53,12,64,35,2,INK);
        box(c,55,15,62,33,1,OAK);
        box(c,51,11,66,18,2,INK);
        box(c,53,13,64,16,1,HONEY);
        box(c,12,32,68,74,3,INK);
        box(c,14,34,66,71,1,0xffffcf80);
        for(int y=45;y<=68;y+=8) line(c,15,y,65,y,1.4f,0xffeba05a);
        path.rewind(); path.moveTo(14,36); path.lineTo(40,14);
        path.lineTo(66,36); path.lineTo(66,44); path.lineTo(40,25);
        path.lineTo(14,44); path.close(); solid(c,HONEY);
        path.rewind(); path.moveTo(8,36); path.lineTo(40,10); path.lineTo(72,36);
        border(c,14,rim); border(c,10,INK); border(c,6,PINE);
        line(c,8,34,40,8,2,0xff71bfa2);
        line(c,40,8,72,34,2,0xff71bfa2);
        heart(c,40,31,.92f,INK);
        box(c,25,39,55,73,15,INK);
        box(c,25,54,55,73,0,INK);
        box(c,28,42,52,70,12,hot?SUN:0xff392836);
        box(c,28,55,52,71,0,hot?SUN:0xff392836);
        if(hot) oval(c,28,63,52,71,CREAM);
        box(c,20,69,60,76,3,INK);
        box(c,22,71,58,74,1,HONEY);
        for(int k=0;k<2;k++) {
            int x=k==0?14:66;
            dot(c,x,66,11,rim); dot(c,x,66,9,PINE);
            dot(c,x,64,6,LEAF);
            dot(c,x,62,3,CREAM); dot(c,x,62,1.6f,SUN);
        }
    }

    private void table(Canvas c,int rim,float bite) {
        oval(c,6,67,102,81,0x46000000);
        for(int k=0;k<2;k++) {
            int foot=k==0?21:87, joint=k==0?35:73;
            line(c,joint,48,foot,72,14,rim);
            line(c,joint,48,foot,72,10,INK);
            line(c,joint,48,foot,72,6,OAK);
        }
        box(c,7,56,101,68,4,rim);
        box(c,9,58,99,66,2,INK);
        box(c,11,60,97,64,1,HONEY);
        line(c,12,61,96,61,1,0xffffdc8a);
        box(c,4,39,104,55,4,rim);
        box(c,6,41,102,53,3,INK);
        box(c,8,43,100,51,1,OAK);
        path.rewind(); path.moveTo(8,45); path.lineTo(16,33); path.lineTo(92,33);
        path.lineTo(100,45); path.close();
        border(c,8,rim); border(c,4,INK); solid(c,0xffffc67a);
        line(c,15,39,90,39,1,HONEY);
        line(c,10,44,98,44,1,CREAM);
        oval(c,13,39,63,45,0x4290472b);
        // Gingham runner drapes over the front of the tabletop.
        box(c,61,33,91,57,2,INK);
        box(c,62,33,90,55,1,CREAM);
        for(int i=0;i<4;i++) {
            box(c,62+8*i,33,66+8*i,55,0,0x9ce94744);
            if(i<3) box(c,62,33+8*i,90,37+8*i,0,0x9ce94744);
        }
        oval(c,60,36,93,44,0x8845352b);
        box(c,62,32,91,43,6,INK);
        box(c,64,34,89,41,4,PINE);
        oval(c,61,29,92,39,INK);
        oval(c,63,31,90,37,CREAM);
        oval(c,65,32,88,36,0xffccddc8);
        if(food>=1) berry(c,71,31,RED);
        if(food>=2) berry(c,82,31,SUN);
        if(food>=3) berry(c,77,28,0xfff79337);
        if(food>=4) berry(c,75,22,RED);
        if(bite>=0 && bite<1) {
            float arc=(float)Math.sin(bite*Math.PI);
            float x=76-20*bite,y=26-15*arc;
            dot(c,x,y,4*arc,INK); dot(c,x,y,3*arc,SUN);
            heart(c,87+4*bite,22-14*bite,.9f*arc+.01f,CREAM);
        }
        if(dropTime>=0 && dropped>0) {
            float t=Math.min(1,Math.max(0,(SystemClock.uptimeMillis()-dropTime)/650f));
            for(int i=0;i<dropped;i++) {
                float x=76+(i%2==0?1:-1)*(7+7*i)*t;
                float y=28+44*t-(float)Math.sin(t*Math.PI)*(19+3*i);
                int save=c.save();
                c.translate(x,y);
                c.rotate((i%2==0?1:-1)*210*t);
                berry(c,0,0,i%2==0?RED:SUN);
                c.restoreToCount(save);
            }
        }
    }

    private void berry(Canvas c,int x,int y,int color) {
        dot(c,x,y,5.5f,INK); dot(c,x,y,4,color);
        dot(c,x-1.5f,y-1,1.1f,CREAM);
        line(c,x,y-4,x+3,y-6,2.4f,PINE);
    }
}
