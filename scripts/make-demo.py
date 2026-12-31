#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
"""A made-up desktop for the store pictures: python3 scripts/make-demo.py FACE.png OUT.png
FACE.png comes from: cargo run --example portrait FACE.png"""
from PIL import Image, ImageDraw, ImageFont
import subprocess,sys
def f(n,s,w=None):
    p=subprocess.run(['fc-match','-f','%{file}',n+(':weight=%s'%w if w else '')],capture_output=True,text=True).stdout; return ImageFont.truetype(p,s)
W,H=1600,1000
im=Image.new('RGB',(W,H)); d=ImageDraw.Draw(im)
for y in range(H): d.line((0,y,W,y),fill=(24+y*20//H,44+y*26//H,62+y*34//H))
d.rectangle((0,0,W,30),fill='#0b0d10'); d.text((770,6),'Dec 30  14:20',font=f('Inter',14),fill='#eee')
def win(x,y,w,h,t,bg,bar,fg):
    d.rounded_rectangle((x,y,x+w,y+h),12,fill=bg); d.rounded_rectangle((x,y,x+w,y+44),12,fill=bar); d.rectangle((x,y+30,x+w,y+44),fill=bar)
    d.text((x+w/2,y+22),t,font=f('Inter',15,200),fill=fg,anchor='mm')
win(50,70,700,860,'Support chat','#fafafa','#ebebed','#333')
p=Image.open(sys.argv[1]).crop((140,20,500,380)).resize((150,150)); im.paste(p,(80,140))
d.text((250,150),'Mia Harlow',font=f('Inter',24,200),fill='#222')
d.text((250,188),'Harbor Lane Computers',font=f('Inter',16),fill='#666')
d.text((250,214),'mia@harborlane.example',font=f('Inter',16),fill='#1a5fb4')
d.text((250,240),'(919) 555-0142',font=f('Inter',16),fill='#444')
def bub(y,t,me):
    F=f('Inter',17); ls=t.split('\n'); w=max(d.textlength(l,font=F) for l in ls)+36; h=26*len(ls)+20
    x=720-w if me else 80
    d.rounded_rectangle((x,y,x+w,y+h),14,fill='#d5f2df' if me else '#ececef')
    for i,l in enumerate(ls): d.text((x+18,y+11+26*i),l,font=F,fill='#222')
bub(330,'The new printer works now, thank you!',False)
bub(400,'Great. Here is the Wi-Fi for the shop:\nPassword: Lantern-Quay-58',True)
bub(494,'Got it. Which address does the server have?',False)
bub(564,'192.168.40.17, same as before.',True)
bub(634,'Perfect. The invoice can go to\naccounts@harborlane.example',False)
bub(730,'Will do. Have a good new year!',True)
win(800,120,750,560,'Terminal','#1c1e22','#2a2d33','#ddd')
m=f('DejaVu Sans Mono',15); y=184
for l in [[('$ ','#4ade80'),('ip -brief address','#ddd')],[('enp5s0   UP   192.168.40.23/24','#ddd')],[('',''),],[('$ ','#4ade80'),('ip link show enp5s0','#ddd')],[('link/ether 3c:7c:3f:1e:22:9a','#ddd')],[('',''),],[('$ ','#4ade80'),('cat deploy.env','#ddd')],[('API_KEY=','#7cb7ff'),('sk-harbor-9fK2mQ7xLp4Vt8Zr3Nw6','#ddd')],[('REGION=east','#ddd')],[('',''),],[('$ ','#4ade80'),('uptime','#ddd')],[(' 14:20:11 up 12 days,  2 users','#ddd')],[('$ ','#4ade80')]]:
    x=824
    for a in l:
        d.text((x,y),a[0],font=m,fill=a[1] or '#ddd'); x+=d.textlength(a[0],font=m)
    y+=30
im.save(sys.argv[2])
