from assets import MOD,write
import json
# Color spans and stock inline stat glyphs. The UI adds names and live cooldowns.
strings={
'en':('Brewmaster','Mug Swing','Craft Beer','Well-Grilled BBQ','Cheers!',
'Deals {ad} physical damage.',
'Heals another allied champion for {beer} HP and grants {speed} attack speed for {three}.',
'Heals another allied champion for {meal} HP. Blocks new pulls, grabs and knockbacks for {guard}.',
'All nearby champions, including Brewmaster and enemies, gain {toast} attack speed for {four}. Enemies also lose {loss} Armor and Magic Resistance.'),
'ko':('브루마스터','맥주잔 휘두르기','수제 맥주','잘 구운 바베큐','건배!',
'{ad}의 물리 피해를 입힙니다.',
'자신을 제외한 아군 챔피언 한 명의 체력을 {beer}만큼 회복시키고 {three} 동안 공격 속도를 {speed} 높입니다.',
'자신을 제외한 아군 챔피언 한 명의 체력을 {meal}만큼 회복시킵니다. {guard} 동안 새로 받는 끌어당기기, 붙잡기, 밀치기를 막습니다.',
'자신과 적을 포함한 주변 모든 챔피언의 공격 속도가 {four} 동안 {toast} 증가합니다. 적은 같은 시간 동안 방어력과 마법 저항력이 각각 {loss} 감소합니다.'),
'ja':('醸造家','ジョッキ殴り','クラフトビール','特製バーベキュー','乾杯！',
'{ad}の物理ダメージを与える。',
'自分以外の味方チャンピオン1体のHPを{beer}回復し、{three}間、攻撃速度を{speed}上げる。',
'自分以外の味方チャンピオン1体のHPを{meal}回復し、{guard}間、新たな引き寄せ、拘束、ノックバックを防ぐ。',
'自身と敵を含む周囲の全チャンピオンの攻撃速度が{four}間{toast}上がる。さらに敵の防御力と魔法防御力がそれぞれ{loss}下がる。'),
'zh-hans':('酿酒师','酒杯挥击','精酿啤酒','炭烤肉排','干杯！',
'造成{ad}的物理伤害。',
'为另一名友方英雄恢复{beer}点生命值，并使其攻击速度提高{speed}，持续{three}。',
'为另一名友方英雄恢复{meal}点生命值，并在{guard}内阻挡新的拉拽、抓取和击退效果。',
'周围所有英雄（包括自身和敌方英雄）的攻击速度提高{toast}，持续{four}。期间敌方英雄的护甲和魔法抗性各降低{loss}点。'),
'zh-hant':('釀酒師','酒杯揮擊','精釀啤酒','炭烤肉排','乾杯！',
'造成{ad}的物理傷害。',
'為另一名友方英雄恢復{beer}點生命值，並使其攻擊速度提高{speed}，持續{three}。',
'為另一名友方英雄恢復{meal}點生命值，並在{guard}內阻擋新的拉扯、抓取和擊退效果。',
'周圍所有英雄（包括自身與敵方英雄）的攻擊速度提高{toast}，持續{four}。期間敵方英雄的物理防禦和魔法防禦各降低{loss}點。'),
'fr':('Brasseur','Coup de chope','Bière artisanale','Grillades','Santé !',
'Inflige {ad} de dégâts physiques.',
'Rend {beer} PV à un coéquipier et augmente sa vitesse d’attaque de {speed} pendant {three}.',
'Rend {meal} PV à un autre champion allié. Bloque les tentatives d’attraction, de saisie et de repoussement pendant {guard}.',
'Tous les champions proches, Brasseur et ennemis compris, gagnent {toast} de vitesse d’attaque pendant {four}. Les ennemis perdent aussi {loss} points d’armure et de résistance magique.'),
'ru':('Пивовар','Удар кружкой','Крафтовое пиво','Жаркое','Будем!',
'Наносит физический урон в размере {ad}.',
'Восстанавливает другому союзному чемпиону {beer} ОЗ и повышает его скорость атаки на {speed} на {three}.',
'Восстанавливает другому союзному чемпиону {meal} ОЗ. На {guard} защищает от новых притягиваний, захватов и отбрасываний.',
'На {four} скорость атаки всех чемпионов рядом, включая Пивовара и врагов, растёт на {toast}. Броня и сопротивление магии врагов снижаются на {loss}.'),
'vi':('Thợ Nấu Bia','Vung Cốc','Bia Thủ Công','Thịt Nướng','Cạn Ly!',
'Gây {ad} sát thương vật lý.',
'Hồi {beer} máu cho một tướng đồng minh khác và tăng {speed} tốc độ đánh trong {three}.',
'Hồi {meal} máu cho một tướng đồng minh khác. Chặn các hiệu ứng kéo, bắt giữ và đẩy lùi mới trong {guard}.',
'Mọi tướng ở gần, kể cả bản thân và tướng địch, được tăng {toast} tốc độ đánh trong {four}. Tướng địch còn bị giảm {loss} giáp và kháng phép trong thời gian này.')}
p=MOD/'text/champion.i18n';d=json.loads(p.read_text());hero='original_brewmaster'
def color(x,c='ffce49'):return f'<#{c}ff>{x}<>'
def glyph(x):return f'<i#asset/base/ui/banpick/champion_stat_icon:{x}_0>'
assert d.keys()==strings.keys()
for lang,(name,*rows) in strings.items():
    unit={'ko':'초','ja':'秒','zh-hans':'秒','zh-hant':'秒','fr':' s','vi':' giây','ru':' с'}.get(lang,'s')
    duration=lambda x:color(str(x).replace('.',',' if lang in ('fr','ru','vi') else '.')+unit)
    def heal(n,r):return color(str(n),'81edac')+' + '+glyph('ap')+color(f'{r}%','a994f7')
    spans=dict(ad=glyph('ad')+color('100%','ff9028'),beer=heal(90,55),meal=heal(110,65),three=duration(3),guard=duration(1.25),four=duration(4),speed=color('25%','c0f363'),toast=color('15%','c0f363'),loss=color('12','ff9370'))
    d[lang]['skill_name'][hero]=dict(zip(('attack','skill1','skill2','ult'),rows[:4]))
    d[lang]['description'][hero]={'name':name,**{k:t.format(**spans) for k,t in zip(('attack','skill','skill2','ult'),rows[4:])}}
write(p,d)
