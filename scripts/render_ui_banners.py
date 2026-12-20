"""Reproducible original vector-style banners. Optional tooling: Pillow only."""
from pathlib import Path
import math
from PIL import Image, ImageDraw, ImageFont, ImageFilter
ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'assets/ui'
FONT = ROOT / 'assets/font2.ttf'

def font(size):
    return ImageFont.truetype(str(FONT), size)

def render(kind, phase=0):
    w, h = 960, 540
    image = Image.new('RGB', (w, h))
    pixels = image.load()
    for y in range(h):
        for x in range(w):
            cyan = math.exp(-((x-770)**2+(y-140)**2)/65000)
            pink = math.exp(-((x-160)**2+(y-510)**2)/85000)
            pixels[x,y] = (int(7+24*pink+3*cyan), int(12+30*cyan), int(25+35*cyan+28*pink))
    d = ImageDraw.Draw(image)
    for x in range(0,w,40):
        d.line((x,0,x,h), fill=(19,30,47))
    for y in range(0,h,40):
        d.line((0,y,w,y), fill=(19,30,47))
    d.rounded_rectangle((30,30,930,510),radius=28,outline=(54,81,105),width=2)
    d.text((64,60),'MULTI / MUSICBOT',font=font(20),fill=(122,226,237))
    titles = {'start':('PRESS PLAY.', 'Your group. Your sound.'),
              'help':('FIND YOUR FLOW.', 'Music + moderation, within reach.'),
              'stats':('IN THE MIX.', 'A snapshot. Not a readiness guarantee.')}
    title, subtitle = titles[kind]
    d.text((62,147),title,font=font(49),fill=(239,248,255))
    d.text((65,221),subtitle,font=font(21),fill=(157,182,203))
    labels = {'start':['MUSIC','COMMUNITY','CONTROL'], 'help':['EXPLORE','COMMANDS','SETTINGS'],
              'stats':['UPTIME','RESOURCES','ACTIVITY']}[kind]
    for i,label in enumerate(labels):
        x=64+i*170
        d.rounded_rectangle((x,285,x+154,324),radius=16,fill=(20,38,55),outline=(43,72,89))
        d.text((x+15,294),label,font=font(13),fill=(150,229,231))
    glow=Image.new('RGB',(w,h));g=ImageDraw.Draw(glow)
    for i in range(46):
        x=66+i*18
        height=int(12+54*(0.5+0.5*math.sin(i*.63+phase))*(0.6+0.4*math.sin(i*.21+phase)))
        color=(int(100+120*i/46),int(228-65*i/46),240)
        g.rounded_rectangle((x,405-height,x+8,405+height),radius=4,fill=color)
    from PIL import ImageChops
    image=ImageChops.add(image,glow.filter(ImageFilter.GaussianBlur(12)))
    image=ImageChops.add(image,glow)
    d=ImageDraw.Draw(image)
    d.text((65,474),'BUILT FOR TELEGRAM     /     SOUND WITHOUT THE CLUTTER',font=font(12),fill=(133,158,182))
    return image

if __name__ == '__main__':
    OUT.mkdir(parents=True,exist_ok=True)
    for kind in ['start','help','stats']:
        render(kind).save(OUT/f'{kind}.png',optimize=True)
    frames=[render('start',i*math.tau/24).resize((720,405)).quantize(colors=96) for i in range(24)]
    frames[0].save(OUT/'start.gif',save_all=True,append_images=frames[1:],duration=80,loop=0,optimize=False,disposal=2)
