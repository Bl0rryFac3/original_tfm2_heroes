"""Render the seven guide PNGs and collection using the original template."""
from layout import *
import shutil

def guide(l,k):
 return lang[l][k]

@lru_cache(None)
def shot(k):
 return im(master.M / (k + ".png"))

def footer(a):
 a.footer()
def place(a,k,x,y,w,h):
 a.p.paste(ImageOps.fit(shot(k),(w,h),Image.Resampling.NEAREST),(x,y))
def detail(l,k):
 # Same header, portrait, contact still, ruled kit and dark ultimate as legacy/render.detail.
 ko=l=='ko';t=guide(l,k);a=Page(l,k,(1440,1328))
 dark,tint,light,hue=HUES[k]
 a.top(a.t['card']+'   /   %02d'%(keys.index(k)+1))
 a.rect(50,102,606,389,tint)
 a.txt(82,141,t['role']+'    ·    '+t['lane'],24,hue,1,327)
 a.txt(80,202,t['name'],88,INK,2,332)
 pattern(a.d,k,83,318,144,hue)
 a.para(82,371,t['tagline'],319,97,27,dark)
 hero(a.p,k,(419,132,219,326))
 place(a,k,674,102,716,326)
 a.rect(674,428,716,63,dark)
 a.txt(699,448,t['still'],25,MILK,1,665)
 bounds={'mg':[525,656,838,1016,1262],'sm':[525,654,900,1087,1262],'bm':[525,705,949,1262],'ac':[525,654,854,1033,1262],'se':[525,646,865,1030,1262],'bk':[525,684,888,1096,1262],'lb':[525,713,927,1262]}[k]
 for i,y,y2 in zip([j for j in range(4) if t['kit'][j]],bounds,bounds[1:]):
  a.rect(50,y,703,2,RULE)
  a.txt(52,y+21,a.t['tags'][i],19,hue,1,168)
  a.txt(230,y+14,t['kit'][i],42,INK,2,318 if i>1 else 388)
  if i>=2:a.txt(747,y+22,a.cooldown(k,i),21,hue,1,196,True)
  if i==1 and k=='sm':master.pips(a.p,3,626,y+20,5)
  has=art(k,i) is not None
  if has:icon(a.p,k,i,52,y+61,60 if y2-y<156 else 72)
  a.para(153 if has else 52,y+67,t['copy'][i],594 if has else 694,y2-y-79,28 if len(bounds)==4 else 26)
 a.rect(781,525,609,737,INK)
 a.txt(820,563,a.t['tags'][4],22,light,1)
 a.txt(1349,563,a.cooldown(k,4),22,light,1,290,True)
 a.txt(818,611,t['kit'][4],69,MILK,2,423)
 icon(a.p,k,4,1269,601,72)
 yy={'mg':[709,894,1110,1246],'sm':[709,884,1040,1246],'ac':[709,900,1090,1246],'lb':[709,884,1062,1246],'se':[709,892,1084,1246]}.get(k,[709,870,1040,1246])
 for (title,s),y,y2 in zip(t['phases'],yy,yy[1:]):
  a.rect(820,y,530,1,'#78616c');a.txt(819,y+14,title,26,light,1,525)
  a.para(820,y+53,s,530,y2-y-62,25,MILK)
 footer(a);a.txt(593,1285,('기본 체력 ' if ko else 'BASE HP  ')+H[k]['hp'],20,hue,1,358)
 a.p.save(path(l,k,'png'),optimize=True)
def roster(l):
 # Preserve the 617 / 705 split of the original collection.
 a=Page(l,'all',(1440,3340));ko=a.ko
 a.top(a.t['roster']+'   /   07');a.rect(50,100,1340,2,RULE)
 a.txt(50,128,'오리지널 히어로' if ko else 'Original Heroes',83,INK,2)
 a.txt(1388,167,'신규 챔피언   /   사서' if ko else 'NEW CHAMPION   /   LIBRARIAN',26,'#624378',1,645,True)
 for i,k in enumerate(keys):
  y=246+i*430;dark,tint,light,hue=HUES[k];v=guide(l,k)
  a.rect(50,y,617,414,tint)
  a.txt(77,y+47,'%02d    /    '%(i+1)+v['role']+'    ·    '+v['lane'],23,hue,1,359)
  a.txt(76,y+115,v['name'],68,INK,2,354)
  pattern(a.d,k,78,y+206,150,hue)
  for j in range(3):icon(a.p,k,j+2,77+j*69,y+260,48)
  hero(a.p,k,(440,y+14,202,316))
  a.rect(78,y+350,558,1,hue)
  a.txt(78,y+369,v['kit'][4],29,dark,2,323);a.txt(637,y+373,a.cooldown(k,4),21,hue,1,200,True)
  place(a,k,685,y,705,313)
  a.rect(685,y+313,705,101,dark)
  a.para(710,y+331,v['summary'],652,74,26,MILK)
 footer(a);a.p.save(path(l,'all','png'),optimize=True)
def banner(l):
 a=Page(l,'all',(1440,664));a.top(a.t['roster']+'   /   07')
 a.rect(50,102,1340,498,INK)
 a.txt(87,143,'일곱 챔피언' if a.ko else 'Seven champions',79,MILK,2,660)
 a.txt(1342,172,'신규 챔피언  /  사서' if a.ko else 'NEW CHAMPION   /   LIBRARIAN',28,HUES['lb'][2],1,532,True)
 for i,k in enumerate(keys):
  x=80+184*i;dark,tint,light,hue=HUES[k]
  a.rect(x,252,174,223,tint)
  hero(a.p,k,(x+5,265,164,197))
  name=local(k,l);size=30
  while font(l,1,size).getlength(name)>169:size-=1
  a.txt(x+87-int(font(l,1,size).getlength(name)/2),506,name,round(size/.9) if a.ko else size,MILK,1,169)
  pattern(a.d,k,x+44,555,88,light)
 footer(a);out=path(l,'all','png').parent
 a.p.save(out/('Seven-Champions'+('-ko' if a.ko else '')+'.png'),optimize=True)
 shutil.copyfile(master.M/'logo.png',out/'logo.png')
if __name__=='__main__':
 for l in lang:
  for k in keys:detail(l,k)
  roster(l);banner(l)
 for t in sorted(metrics,key=lambda m:m[2])[:13]:print(*t[:4],t[4][:41])
