#!/usr/bin/env python3
"""Generate logo.svg, print.png and demo.gif (PIL) for ARA 1551."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#a3e635"; NAME="ARA 1551"; TITLE="Campaign Finance Notebook"
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def font(sz):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p,sz)
    return ImageFont.load_default()
def frame(t=0.0):
    im=Image.new("RGB",(1200,675),(11,16,32)); d=ImageDraw.Draw(im,"RGBA"); acc=rgb(ACC)
    for i in range(9): d.ellipse([880-i*36,-160-i*20,1420-i*36,380-i*20],fill=acc+(14,))
    d.rounded_rectangle([48,44,1152,631],28,fill=(255,255,255,14),outline=(255,255,255,45),width=2)
    d.rounded_rectangle([84,84,300,128],22,fill=acc); d.text((104,94),NAME,fill=(11,16,32),font=font(26))
    d.text((84,156),TITLE,fill=(238,242,255),font=font(44))
    d.text((84,222),"donation ledger columns",fill=(174,185,212),font=font(27))
    bars=[82,64,47,91,58]
    for i,h in enumerate(bars):
        x=110+i*150; hh=int(h*2.6*(0.55+0.45*t)); d.rounded_rectangle([x,560-hh,x+86,560],14,fill=acc+(235,))
        d.text((x+8,574),str(h)+"%",fill=(226,232,240),font=font(24))
    d.rounded_rectangle([900,300,1080,560],22,fill=(255,255,255,18),outline=acc+(255,),width=3)
    d.text((936,340),"EN PT ES",fill=acc+(255,),font=font(30)); d.text((936,410),"127.0.0.1",fill=(226,232,240),font=font(24))
    d.text((936,460),":15510",fill=(226,232,240),font=font(34))
    return im
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    logo=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128"><rect width="128" height="128" rx="28" fill="#0b1020"/><circle cx="64" cy="52" r="26" fill="none" stroke="{ACC}" stroke-width="9"/><path d="M28 104h72" stroke="{ACC}" stroke-width="9" stroke-linecap="round"/><text x="64" y="60" text-anchor="middle" font-family="sans-serif" font-size="19" font-weight="bold" fill="#eef2ff">1551</text></svg>\n'
    open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
    frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
