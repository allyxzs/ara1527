#!/usr/bin/env python3
"""Generate print.png, demo.gif and logo.svg (PIL). Deterministic."""
import os
from PIL import Image, ImageDraw
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets");os.makedirs(ROOT,exist_ok=True)
PAL="#d6c48f";N=1527;NAME="Inheritance Share Calculator";HERO="tree"
def rgb(h):return tuple(int(h[i:i+2],16) for i in (1,3,5))
def frame(t=0):
 im=Image.new("RGB",(1100,620),(7,11,20));d=ImageDraw.Draw(im);c=rgb(PAL)
 d.rounded_rectangle([30,30,1070,590],28,fill=(15,23,42),outline=c,width=2)
 d.rounded_rectangle([60,55,130,125],16,fill=c);d.text((78,82),str(N)[-2:],fill=(7,16,24))
 d.text((150,66),f"ARA {N}",fill=c);d.text((150,92),NAME,fill=(238,242,247))
 for i,l in enumerate(["EN","PT","ES"]):
  x=880+i*62;d.rounded_rectangle([x,58,x+50,92],17,fill=c if i==0 else (30,41,59));d.text((x+15,68),l,fill=(7,16,24) if i==0 else (226,232,240))
 if HERO=="scale":
  d.line([250,220,850,190],fill=c,width=7);d.line([550,205,550,400],fill=c,width=9)
  for cx,lab in [(280,"8,000"),(820,"5,000")]:
   d.arc([cx-110,250,cx+110,400],0,180,fill=c,width=6);d.text((cx-28,300),lab,fill=(238,242,247))
 elif HERO=="twohomes":
  for i in range(28):
   x=300+(i%7)*72;y=180+(i//7)*72
   d.rounded_rectangle([x,y,x+58,y+58],12,fill=c if i%4<2 else (30,41,59));d.text((x+22,y+20),str(i+1),fill=(7,16,24) if i%4<2 else (226,232,240))
  d.text((120,300),"HOME A",fill=c);d.text((880,300),"HOME B",fill=c)
 elif HERO=="tree":
  for x2,y2 in [(300,200),(800,200),(430,170),(670,170)]:d.line([550,420,550,300,x2,y2],fill=c,width=7)
  for x,y in [(300,200),(800,200),(430,170),(670,170),(550,285)]:d.ellipse([x-42,y-42,x+42,y+42],fill=c)
 elif HERO=="envelope":
  d.rounded_rectangle([300,180,800,440],20,outline=c,width=4);d.polygon([(300,180),(800,180),(550,340)],fill=(30,41,59))
  d.ellipse([500,290,600,390],fill=c);d.text((538,322),"OK",fill=(7,16,24))
 else:
  d.rounded_rectangle([300,170,700,450],16,fill=(248,250,252))
  for i in range(5):d.line([340,220+i*34,660,220+i*34],fill=(148,163,184),width=4)
  d.text((340,400),"~ signature ~",fill=(51,65,85));d.ellipse([680,330,820,470],fill=c);d.text((735,382),"S",fill=(69,26,3))
 for i in range(4):
  x=70+i*255;h=46+((i*37+t*18)%60);d.rounded_rectangle([x,520-h,x+200,540],12,fill=c if i%2==0 else (51,65,85))
 return im
frame().save(os.path.join(ROOT,"print.png"))
frames=[frame(t) for t in range(6)];frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=260,loop=0)
logo=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120"><rect width="120" height="120" rx="26" fill="#0f172a"/><circle cx="60" cy="52" r="30" fill="none" stroke="{PAL}" stroke-width="7"/><text x="60" y="102" text-anchor="middle" font-family="sans-serif" font-size="20" font-weight="bold" fill="{PAL}">{str(N)[-2:]}</text></svg>\n'
open(os.path.join(ROOT,"logo.svg"),"w").write(logo)
print("assets ok",N)
