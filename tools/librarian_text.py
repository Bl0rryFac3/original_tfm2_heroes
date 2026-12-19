from assets import MOD,ROOT,write
import json,csv,re
ID='original_librarian'
lines={
'en':('Librarian','Book Swipe','Book Slam','Bookshelf','Runaway Book Cart',
'Deal {a} magic damage.',
'Slam a book onto one enemy for {q} magic damage and stun them for {st}.',
'Raise a shelf with {hp} HP for {four}. Each enemy champion is rooted once for {bind} on contact. If destroyed, it spills books for {w} magic damage nearby.',
'Send a cart straight ahead. On hitting a wall or enemy champion, deal {r} magic damage nearby. A direct hit deals {b} extra magic damage and stuns for {long}. Scattered books slow enemies on them by {slow} for up to {three}.'),
'ko':('사서','책 휘두르기','책 내려치기','책장 소환','폭주하는 북카트',
'{a}의 마법 피해를 입힙니다.',
'책으로 적 하나를 내려쳐 {q}의 마법 피해를 입히고 {st}간 기절시킵니다.',
'{four} 동안 체력이 {hp}인 책장을 소환합니다. 닿은 적 챔피언은 한 번씩 {bind}간 속박됩니다. 파괴되면 책이 쏟아져 주변 적에게 {w}의 마법 피해를 입힙니다.',
'북카트를 직선으로 밀어 보냅니다. 벽이나 적 챔피언과 충돌하면 주변 적에게 {r}의 마법 피해를 입힙니다. 직격당한 챔피언은 {b}의 추가 마법 피해를 받고 {long}간 기절합니다. 쏟아진 책은 {three}간 남아 그 위에 있는 적의 이동 속도를 {slow} 감소시킵니다.'),
'ja':('司書','本で薙ぎ払い','本の叩きつけ','本棚召喚','暴走ブックカート',
'{a}の魔法ダメージを与える。',
'敵1体に本を叩きつけ、{q}の魔法ダメージを与え、{st}間スタンさせる。',
'HPが{hp}の本棚を{four}間召喚する。触れた敵チャンピオンを1体につき1回だけ{bind}間束縛する。破壊されると本がこぼれ、周囲の敵に{w}の魔法ダメージを与える。',
'カートを直進させる。壁か敵チャンピオンに衝突すると周囲に{r}の魔法ダメージ。直撃した敵にはさらに{b}の魔法ダメージを与え、{long}間スタンさせる。散らばった本は{three}間残り、上にいる敵の移動速度を{slow}低下させる。'),
'zh-hans':('图书管理员','挥书横扫','重书猛击','召唤书架','失控的书车',
'造成{a}魔法伤害。',
'用书猛击一名敌人，造成{q}魔法伤害并使其眩晕{st}。',
'召唤生命值为{hp}的书架，持续{four}。每名敌方英雄首次接触时被禁锢{bind}。书架被摧毁时，书本散落，对周围敌人造成{w}魔法伤害。',
'推出直线行驶的书车。撞到墙壁或敌方英雄时，对周围敌人造成{r}魔法伤害。被直接撞中的英雄额外受到{b}魔法伤害并眩晕{long}。散落的书本持续{three}，使站在上面的敌人减速{slow}。'),
'zh-hant':('圖書管理員','揮書橫掃','重書猛擊','召喚書架','失控的書車',
'造成{a}魔法傷害。',
'用書猛擊一名敵人，造成{q}魔法傷害並使其暈眩{st}。',
'召喚生命值為{hp}的書架，持續{four}。每名敵方英雄首次碰觸時會被束縛{bind}。書架遭摧毀時，散落的書本對周圍敵人造成{w}魔法傷害。',
'推出直線行駛的書車。撞上牆壁或敵方英雄時，對周圍敵人造成{r}魔法傷害。被直接撞中的英雄額外受到{b}魔法傷害並暈眩{long}。散落的書本持續{three}，使站在上面的敵人緩速{slow}。'),
'fr':('Bibliothécaire','Revers de livre','Coup de grimoire','Étagère','Chariot fou',
'Inflige {a} dégâts magiques.',
'Frappe un ennemi avec un livre, lui inflige {q} dégâts magiques et l’étourdit pendant {st}.',
'Invoque une étagère de {hp} PV pendant {four}. Chaque champion ennemi est enraciné {bind} au premier contact. Si elle est détruite, les livres infligent {w} dégâts magiques aux ennemis proches.',
'Le chariot file tout droit. Au choc contre un mur ou un champion ennemi, il inflige {r} dégâts magiques autour de lui. Le champion percuté subit {b} dégâts magiques de plus et un étourdissement de {long}. Les livres restent {three} au sol et ralentissent de {slow} les ennemis dessus.'),
'ru':('Библиотекарь','Взмах книгой','Удар томом','Книжный шкаф','Неуправляемая тележка',
'Наносит {a} магического урона.',
'Бьёт врага книгой, нанося {q} магического урона и оглушая на {st}.',
'Призывает шкаф с {hp} ОЗ на {four}. При первом касании каждый вражеский чемпион обездвиживается на {bind}. Если шкаф разрушен, книги наносят врагам рядом {w} магического урона.',
'Тележка едет прямо. При ударе о стену или вражеского чемпиона наносит {r} магического урона вокруг. Сбитый чемпион получает ещё {b} магического урона и оглушение на {long}. Книги лежат {three} и замедляют стоящих на них врагов на {slow}.'),
'vi':('Thủ Thư','Quét Sách','Nện Sách','Triệu Hồi Kệ Sách','Xe Sách Mất Lái',
'Gây {a} sát thương phép.',
'Nện sách vào một kẻ địch, gây {q} sát thương phép và làm choáng trong {st}.',
'Triệu hồi kệ sách có {hp} Máu trong {four}. Mỗi tướng địch bị trói chân {bind} khi chạm lần đầu. Khi kệ bị phá hủy, sách rơi ra gây {w} sát thương phép lên kẻ địch gần đó.',
'Đẩy xe đi thẳng. Khi va vào tường hoặc tướng địch, xe gây {r} sát thương phép xung quanh. Tướng bị đâm trực tiếp chịu thêm {b} sát thương phép và bị choáng {long}. Sách nằm trên đất {three}, làm chậm {slow} kẻ địch đứng trên đó.')}
p=MOD/'text/champion.i18n';d=json.loads(p.read_text())
def span(x,c='ffce49'):return '<#'+c+'ff>'+str(x)+'<>'
def scale(x,stat='ap'):return '<i#asset/base/ui/banpick/champion_stat_icon:'+stat+'_0>'+span(str(x)+'%','a994f7' if stat=='ap' else 'ff9028')
def magic(n,x):return span(n,'a994f7')+' + '+scale(x)
assert d.keys()==lines.keys()
rows=[]
for l,(name,*seq) in lines.items():
 unit={'ko':'초','ja':'秒','zh-hans':'秒','zh-hant':'秒','fr':' s','vi':' giây','ru':' с'}.get(l,'s')
 def t(n):return span((str(n).replace('.',',') if l in ['ru','fr','vi'] else str(n))+unit)
 a=dict(a=scale(85,'ad')+' + '+scale(50),q=magic(90,80),w=magic(70,60),hp=span(260,'81edac')+' + '+scale(60),r=magic(125,75),b=magic(75,45),three=t(3),four=t(4),bind=t(.6),st=t(.75),long=t(1.25),slow=span('30%','ff9370'))
 d[l]['skill_name'][ID]=dict(zip(('attack','skill1','skill2','ult'),seq[:4],strict=True))
 d[l]['description'][ID]={'name':name,**{k:x.format(**a) for k,x in zip(('attack','skill','skill2','ult'),seq[4:],strict=True)}}
 for key,tip in d[l]['description'][ID].items():rows.append([l,name,key,re.sub('<[^>]+>|<>','',tip.replace('icon:ad_0>','icon:ad_0>[AD]').replace('icon:ap_0>','icon:ap_0>[AP]'))])
write(p,d)
with (ROOT/'docs/librarian/Localization/Cards.csv').open('w',newline='',encoding='utf8') as f:
 w=csv.writer(f);w.writerow(['locale','champion','slot','copy']);w.writerows(rows)
