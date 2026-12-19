from assets import MOD,write
import json
lines={
'en':('Blood Knight','Greatsword Strike','Bloodthirst','Blood Sword','Blood Chain','Blood Frenzy',
'Deal {a} physical damage.',
'For each {hp} of missing HP, gain {h} attack speed and {p} percentage points of Life Steal. Round each total down.',
'Sweep in front for {q} physical damage. Recover {ch} of HP lost to the hit by champions and {mn} by minions and regular jungle monsters.',
'Deal {w} physical damage to an enemy champion. Pull them up to {dist} units toward you, then stun for {one}.',
'Gain {ad} Attack, {as_} attack speed and {v} percentage points of Life Steal for {eight}.'),
'ko':('혈기사','대검 공격','피의 갈증','혈검','피의 사슬','혈의 광란',
'{a}의 물리 피해를 입힙니다.',
'잃은 체력 {hp}당 공격 속도가 {h}, 생명력 흡수가 {p}%p 증가합니다. 각 증가량의 소수점 이하는 버립니다.',
'전방을 베어 {q}의 물리 피해를 입힙니다. 이 공격으로 챔피언이 잃은 체력의 {ch}, 미니언과 일반 정글 몬스터가 잃은 체력의 {mn}만큼 체력을 회복합니다.',
'적 챔피언에게 {w}의 물리 피해를 입히고 자신 쪽으로 최대 {dist}만큼 끌어당긴 뒤 {one}간 기절시킵니다.',
'{eight}간 공격력이 {ad}, 공격 속도가 {as_}, 생명력 흡수가 {v}%p 증가합니다.'),
'ja':('血の騎士','大剣の一撃','血の渇き','血剣','血の鎖','血の狂乱',
'{a}の物理ダメージを与える。',
'失ったHP{hp}ごとに攻撃速度が{h}、ライフスティールが{p}ポイント上昇。各上昇量の小数点以下は切り捨て。',
'前方を薙ぎ払い、{q}の物理ダメージを与える。この攻撃で失わせたHPのうち、チャンピオンなら{ch}、ミニオンと通常の中立モンスターなら{mn}を回復する。',
'敵チャンピオンに{w}の物理ダメージを与え、最大{dist}引き寄せてから{one}間スタンさせる。',
'{eight}間、攻撃力が{ad}、攻撃速度が{as_}、ライフスティールが{v}ポイント上昇する。'),
'zh-hans':('血骑士','巨剑斩击','嗜血','血剑','鲜血锁链','鲜血狂怒',
'造成{a}物理伤害。',
'每损失{hp}生命值，攻击速度提高{h}，生命偷取提高{p}个百分点。各项总加成向下取整。',
'横扫前方，造成{q}物理伤害。回复相当于本次攻击使敌方英雄损失生命值的{ch}、小兵和普通野怪损失生命值的{mn}的生命值。',
'对敌方英雄造成{w}物理伤害，将其向自己拉近最多{dist}距离，随后使其眩晕{one}。',
'{eight}内攻击力提高{ad}，攻击速度提高{as_}，生命偷取提高{v}个百分点。'),
'zh-hant':('血騎士','巨劍斬擊','嗜血','血劍','鮮血鎖鏈','鮮血狂怒',
'造成{a}物理傷害。',
'每失去{hp}生命，攻速提高{h}，普攻吸血提高{p}個百分點。各項總加成無條件捨去小數。',
'橫掃前方，造成{q}物理傷害。依本次攻擊使目標損失的生命回復自身生命，英雄為{ch}，小兵與一般野怪為{mn}。',
'對敵方英雄造成{w}物理傷害，將其拉近最多{dist}距離，接著暈眩{one}。',
'{eight}內攻擊力提高{ad}，攻速提高{as_}，普攻吸血提高{v}個百分點。'),
'fr':('Chevalier de sang','Coup d’espadon','Soif de sang','Lame de sang','Chaîne de sang','Frénésie sanguine',
'Inflige {a} dégâts physiques.',
'Par tranche de {hp} de PV manquants, gagne {h} de vitesse d’attaque et {p} point de vol de vie. Chaque total est arrondi à l’entier inférieur.',
'Frappe devant lui et inflige {q} dégâts physiques. Récupère {ch} des PV perdus par les champions touchés et {mn} de ceux perdus par les sbires et monstres ordinaires.',
'Inflige {w} dégâts physiques à un champion ennemi, l’attire sur un maximum de {dist} unités, puis l’étourdit pendant {one}.',
'Pendant {eight}, gagne {ad} d’attaque, {as_} de vitesse d’attaque et {v} points de vol de vie.'),
'ru':('Рыцарь крови','Удар двуручником','Жажда крови','Кровавый меч','Кровавая цепь','Кровавое неистовство',
'Наносит {a} физического урона.',
'За каждый {hp} потерянного здоровья скорость атаки растёт на {h}, вампиризм — на {p} п. п. Суммарные бонусы округляются вниз.',
'Удар перед собой наносит {q} физического урона. Рыцарь восстанавливает {ch} здоровья, потерянного от удара чемпионами, и {mn} от потерь миньонов и обычных монстров.',
'Наносит чемпиону {w} физического урона, притягивает его на расстояние до {dist} ед. и оглушает на {one}.',
'На {eight} повышает силу атаки на {ad}, скорость атаки на {as_} и вампиризм на {v} п. п.'),
'vi':('Kỵ Sĩ Máu','Chém Trọng Kiếm','Khát Máu','Huyết Kiếm','Xích Máu','Cuồng Huyết',
'Gây {a} sát thương vật lý.',
'Mỗi {hp} máu đã mất tăng {h} tốc đánh và {p} điểm phần trăm hút máu. Làm tròn xuống từng tổng chỉ số.',
'Chém phía trước, gây {q} sát thương vật lý. Hồi máu bằng {ch} lượng máu tướng địch mất do đòn này và {mn} lượng máu lính và quái rừng thường mất.',
'Gây {w} sát thương vật lý lên một tướng địch, kéo mục tiêu lại gần tối đa {dist} đơn vị rồi làm choáng trong {one}.',
'Trong {eight}, tăng {ad} sức mạnh công kích, {as_} tốc đánh và {v} điểm phần trăm hút máu.')}
p=MOD/'text/champion.i18n';d=json.loads(p.read_text())
def span(s,col='ffce49'):return '<#'+col+'ff>'+str(s)+'<>'
def ad(n):return '<i#asset/base/ui/banpick/champion_stat_icon:ad_0>'+span(str(n)+'%','ff9028')
assert d.keys()==lines.keys()
for lang,(name,*seq) in lines.items():
 unit={'ko':'초','ja':'秒','zh-hans':'秒','zh-hant':'秒','fr':' s','vi':' giây','ru':' с'}.get(lang,'s')
 dec=',' if lang in ('fr','ru','vi') else '.'
 a=dict(a=ad(100),hp=span('1%','81edac'),h=span('0'+dec+'5%','c0f363'),p=span('0'+dec+'25','81edac'),q=span(60,'ff9028')+' + '+ad(110),ch=span('20%','81edac'),mn=span('10%','81edac'),w=span(40,'ff9028')+' + '+ad(50),dist=span(36),one=span('1'+unit),ad=span('25%','ff9028'),as_=span('30%','c0f363'),v=span(15,'81edac'),eight=span('8'+unit))
 d[lang]['skill_name']['original_blood_knight']=dict(zip(('attack','passive','skill1','skill2','ult'),seq[:5],strict=True))
 d[lang]['description']['original_blood_knight']={'name':name,**{k:t.format(**a) for k,t in zip(('attack','passive','skill','skill2','ult'),seq[5:],strict=True)}}
write(p,d)
