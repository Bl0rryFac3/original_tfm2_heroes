from assets import MOD,write
import json
lines={
'en':('Soul Escort','Brush','Death Ledger','Death Writ','Soul Lantern Step','Escort to the Underworld',
'Deals {a} magic damage.',
'Mark enemy champions below {hp} HP. Direct hits deal {b} extra magic damage. A marked takedown cuts both basic skill cooldowns by {cut} once per second.',
'Deal {q} magic damage. Champions lose {mr} Magic Resist for {three}. Up to 2 nearby minions or regular monsters take half base damage.',
'Blink through the nearest safe mark for {e} magic damage. Slow by {slow} for {one}. Isolated or feared targets leave 2 pulses of {f}. With no safe mark, flash in place for half base damage and half cooldown.',
'Restrain a champion for {two}, then pull up to {dist} and deal {r} magic damage. Fear up to 2 other nearby champions for {fear}. Broken chains cancel release.'),
'ko':('저승사자','붓질','생사부','사망 선고','혼등 걸음','저승길 인도',
'{a}의 마법 피해를 입힙니다.',
'체력이 {hp} 미만인 적 챔피언을 생사부에 적습니다. 직접 피해를 줄 때 {b}의 추가 마법 피해를 입힙니다. 처치에 관여하면 일반 스킬의 남은 재사용 대기시간이 {cut} 감소합니다. 초당 1회 발동합니다.',
'{q}의 마법 피해를 입히고 챔피언의 마법 저항력을 {three}간 {mr} 낮춥니다. 주변 미니언과 일반 몬스터 최대 2마리에게 기본 피해의 절반을 입힙니다.',
'가까운 표식 대상 너머로 이동해 {e}의 마법 피해를 입히고 {one}간 {slow} 둔화시킵니다. 고립되거나 공포에 걸린 적은 불꽃을 남겨 {f}의 피해를 2회 줍니다. 이동할 수 없으면 제자리에서 기본 피해와 재사용 대기시간이 절반이 됩니다.',
'적을 {two}간 제압한 뒤 최대 {dist}만큼 당겨 {r}의 마법 피해를 입힙니다. 주변 다른 적 챔피언 최대 2명에게 {fear}간 공포를 부여합니다. 사슬이 끊어지면 해제 효과가 사라집니다.'),
'ja':('死神','筆払い','生死簿','死の宣告','魂灯の歩み','黄泉への導き',
'{a}の魔法ダメージを与える。',
'HPが{hp}未満の敵チャンピオンを記す。直撃時に{b}の追加魔法ダメージ。記した敵のキルかアシストで通常スキルの残り時間を{cut}短縮。毎秒1回まで。',
'{q}の魔法ダメージ。チャンピオンの魔法防御を{three}間{mr}下げる。周囲のミニオンか通常モンスター最大2体に基本ダメージの半分を与える。',
'最寄りの印を通り抜け、{e}の魔法ダメージと{one}間{slow}の減速。孤立か恐怖状態なら残り火が{f}のダメージを2回与える。移動不可ならその場で基本ダメージと再使用時間を半減。',
'敵を{two}間拘束し、最大{dist}引き寄せて{r}の魔法ダメージ。周囲の他の敵チャンピオン最大2体に{fear}間恐怖を与える。鎖が切れると中断。'),
'zh-hans':('引魂使','挥笔','生死簿','索命书','引魂灯步','黄泉引路',
'造成{a}魔法伤害。',
'标记生命值低于{hp}的敌方英雄。直接命中额外造成{b}魔法伤害。参与击杀标记目标时，两个普通技能的剩余冷却时间缩短{cut}，每秒至多一次。',
'造成{q}魔法伤害。英雄的魔法抗性降低{mr}，持续{three}。附近至多2个小兵或普通野怪受到一半基础伤害。',
'闪至最近可安全抵达的标记目标身后，造成{e}魔法伤害并减速{slow}，持续{one}。若其孤立或已被恐惧，留下灵火造成2次{f}伤害。无法位移时原地闪光，基础伤害和冷却时间减半。',
'压制目标{two}，随后拉近至多{dist}并造成{r}魔法伤害。恐惧附近至多2名其他敌方英雄{fear}。断链则中断。'),
'zh-hant':('引魂使','揮筆','生死簿','索命書','引魂燈步','黃泉引路',
'造成{a}魔法傷害。',
'標記生命值低於{hp}的敵方英雄。直接命中額外造成{b}魔法傷害。參與擊殺標記目標時，兩個普通技能的剩餘冷卻時間縮短{cut}，每秒至多一次。',
'造成{q}魔法傷害。英雄的魔法抗性降低{mr}，持續{three}。附近至多2個小兵或普通野怪受到一半基礎傷害。',
'閃至最近可安全抵達的標記目標身後，造成{e}魔法傷害並緩速{slow}，持續{one}。若其孤立或已被恐懼，留下靈火造成2次{f}傷害。無法位移時原地閃光，基礎傷害和冷卻時間減半。',
'壓制目標{two}，隨後拉近至多{dist}並造成{r}魔法傷害。恐懼附近至多2名其他敵方英雄{fear}。斷鏈則中斷。'),
'fr':('Passeur des âmes','Coup de pinceau','Registre des morts','Arrêt de mort','Pas de la lanterne','Vers les enfers',
'Inflige {a} dégâts magiques.',
'Marque les champions sous {hp} de PV. Les coups directs infligent {b} dégâts magiques bonus. Participer à leur élimination réduit les délais des deux compétences de base de {cut}, une fois par seconde.',
'Inflige {q} dégâts magiques et réduit la résistance magique des champions de {mr} pendant {three}. Jusqu’à 2 sbires ou monstres ordinaires proches subissent la moitié des dégâts de base.',
'Traverse la marque accessible la plus proche. Inflige {e} dégâts magiques et ralentit de {slow} pendant {one}. Si la cible est isolée ou effrayée, le feu inflige 2 fois {f}. Sur place, dégâts de base et délai divisés par deux.',
'Immobilise et empêche toute attaque ou compétence pendant {two}, attire sur {dist} max et inflige {r} dégâts magiques. Effraie jusqu’à 2 autres champions pendant {fear}. Si la chaîne casse, tout cesse.'),
'ru':('Проводник душ','Взмах кисти','Книга мёртвых','Смертный приговор','Шаг фонаря','В загробный мир',
'Наносит {a} магического урона.',
'Отмечает чемпионов с запасом здоровья ниже {hp}. Прямые удары наносят ещё {b} магического урона. Участие в убийстве отмеченного врага сокращает перезарядку обычных умений на {cut} раз в секунду.',
'Наносит {q} магического урона и снижает сопротивление магии чемпионов на {mr} на {three}. До 2 ближайших миньонов или обычных монстров получают половину базового урона.',
'Проходит сквозь ближайшую доступную метку, наносит {e} магического урона и замедляет на {slow} на {one}. Если цель одна или напугана, огонь дважды наносит {f} урона. Без рывка базовый урон и перезарядка вдвое меньше.',
'Подавляет на {two}, притягивает на расстояние до {dist} и наносит {r} магического урона. Пугает до 2 других чемпионов рядом на {fear}. Обрыв цепи прерывает умение.'),
'vi':('Sứ Giả Dẫn Hồn','Vung Bút','Sổ Sinh Tử','Án Tử','Bước Đèn Hồn','Dẫn Lối Hoàng Tuyền',
'Gây {a} sát thương phép.',
'Đánh dấu tướng địch dưới {hp} máu. Đòn trực tiếp gây thêm {b} sát thương phép. Tham gia hạ gục mục tiêu đã đánh dấu giảm {cut} hồi chiêu của hai kỹ năng thường, tối đa một lần mỗi giây.',
'Gây {q} sát thương phép và giảm {mr} kháng phép của tướng trong {three}. Tối đa 2 lính hoặc quái thường gần đó chịu nửa sát thương cơ bản.',
'Lướt qua mục tiêu có dấu gần nhất nếu an toàn, gây {e} sát thương phép và làm chậm {slow} trong {one}. Nếu địch cô lập hoặc hoảng sợ, lửa gây {f} sát thương 2 lần. Khi đứng yên, sát thương cơ bản và hồi chiêu giảm một nửa.',
'Áp chế địch trong {two}, kéo tối đa {dist} và gây {r} sát thương phép. Gây hoảng sợ cho tối đa 2 tướng địch khác ở gần trong {fear}. Đứt xích sẽ ngắt chiêu.')}
p=MOD/'text/champion.i18n';d=json.loads(p.read_text())
def span(s,col='ffce49'):return '<#'+col+'ff>'+str(s)+'<>'
def magic(n,x):return span(n,'a994f7')+' + <i#asset/base/ui/banpick/champion_stat_icon:ap_0>'+span(str(x)+'%','a994f7')
assert d.keys()==lines.keys()
for l,(name,*seq) in lines.items():
 unit={'ko':'초','ja':'秒','zh-hans':'秒','zh-hant':'秒','fr':' s','vi':' giây','ru':' с'}.get(l,'s')
 def t(n):return span((str(n).replace('.',',') if l in ['ru','fr','vi'] else str(n))+unit)
 a=dict(a=magic(32,70),b=magic(12,12),hp=span('35%','81edac'),cut=t(1.5),q=magic(65,65),mr=span(8,'ff9370'),three=t(3),e=magic(70,60),one=t(1),slow=span('25%','ff9370'),f=magic(20,10),two=t(2),dist=span(24),r=magic(100,50),fear=t(.6))
 d[l]['skill_name']['original_jeoseung_saja']=dict(zip(('attack','passive','skill1','skill2','ult'),seq[:5],strict=True))
 d[l]['description']['original_jeoseung_saja']={'name':name,**{k:x.format(**a) for k,x in zip(('attack','passive','skill','skill2','ult'),seq[5:],strict=True)}}
write(p,d)
