"""Localized Ace description and skill_name tables. Game supplies true cooldowns."""
from assets import MOD,write
import json
lines={
'en':('Ace','Fastball','Windup','Play Ball!','Three Up, Three Down','Perfect Game',
'Throws a baseball for {ad} physical damage.',
'Every {three} champion kills or assists permanently grant {gain} Attack and attack speed. Up to {nine} stacks.',
'Gain {speed} movement speed for {short}. Basic attacks deal {bonus} extra physical damage to the primary target, excluding towers.',
'Heal {heal} HP. For {long}, hitting a champion with a basic attack also deals {split} physical damage to up to two other champions within {radius} of the target.',
'For {long}, boost normal skills and current Windup bonuses by {amp}. Slow enemies within {area} by {slow}. New Windup progress applies afterward.'),
'ko':('에이스','직구','와인드업','플레이볼','삼자범퇴','퍼펙트 게임',
'야구공을 던져 {ad}의 물리 피해를 입힙니다.',
'적 챔피언 처치에 {three}회 관여할 때마다 공격력과 공격 속도가 영구적으로 {gain} 증가합니다. 최대 {nine}회 중첩됩니다.',
'{short} 동안 이동 속도가 {speed} 증가하고 기본 공격 시 주 대상에게 {bonus}의 추가 물리 피해를 입힙니다. 타워는 제외됩니다.',
'체력을 {heal} 회복합니다. {long} 동안 적 챔피언을 기본 공격하면 대상 반경 {radius} 내 다른 적 챔피언 최대 2명에게 각각 {split}의 물리 피해를 입힙니다.',
'{long} 동안 일반 스킬과 기존 와인드업 중첩의 효과가 {amp} 강화되고 반경 {area} 내 적의 이동 속도가 {slow} 감소합니다. 새 중첩은 종료 후 반영됩니다.'),
'ja':('エース','ストレート','ワインドアップ','プレイボール！','三者凡退','完全試合',
'ボールを投げて{ad}の物理ダメージを与える。',
'キルとアシストの合計が{three}増えるたびに攻撃力と攻撃速度が永続的に{gain}上昇する。最大{nine}スタック。',
'{short}間、移動速度が{speed}上昇し、通常攻撃で主対象に{bonus}の追加物理ダメージを与える。タワーは除く。',
'HPを{heal}回復する。{long}間、敵チャンピオンを通常攻撃すると、対象の半径{radius}以内にいる他の敵チャンピオン最大2体にもそれぞれ{split}の物理ダメージを与える。',
'{long}間、通常スキルと獲得済みのワインドアップの効果が{amp}上昇し、半径{area}以内の敵の移動速度が{slow}低下する。新たなスタックは終了後に反映される。'),
'zh-hans':('王牌投手','直球','振臂蓄力','开球！','三上三下','完全比赛',
'投出棒球，造成{ad}物理伤害。',
'每参与{three}次击杀敌方英雄，攻击力和攻击速度永久提升{gain}，最多叠加{nine}层。',
'{short}内移动速度提升{speed}，普攻对主要目标额外造成{bonus}物理伤害，防御塔除外。',
'立即恢复{heal}点生命值。{long}内普攻命中敌方英雄时，对目标周围{radius}范围内最多两名其他敌方英雄各造成{split}物理伤害。',
'{long}内普通技能和已有被动层数的效果增强{amp}，自身周围{area}范围内的敌人减速{slow}。新获得的层数在结束后生效。'),
'zh-hant':('王牌投手','直球','振臂蓄力','開球！','三上三下','完全比賽',
'投出棒球，造成{ad}物理傷害。',
'每參與{three}次擊殺敵方英雄，攻擊力和攻擊速度永久提升{gain}，最多疊加{nine}層。',
'{short}內移動速度提升{speed}，普攻對主要目標額外造成{bonus}物理傷害，防禦塔除外。',
'立即恢復{heal}點生命值。{long}內普攻命中敵方英雄時，對目標周圍{radius}範圍內最多兩名其他敵方英雄各造成{split}物理傷害。',
'{long}內一般技能和已有被動層數的效果增強{amp}，自身周圍{area}範圍內的敵人減速{slow}。新獲得的層數在結束後生效。'),
'fr':('As','Balle rapide','Élan','En jeu !','Trois retraits','Match parfait',
'Lance une balle qui inflige {ad} de dégâts physiques.',
'Chaque série de {three} éliminations ou assistances augmente définitivement l’attaque et la vitesse d’attaque de {gain}. Maximum de {nine} cumuls.',
'Pendant {short}, vitesse de déplacement +{speed}. Les attaques de base infligent {bonus} de dégâts physiques en plus à la cible principale, sauf aux tours.',
'Rend {heal} PV. Pendant {long}, attaquer un champion inflige aussi {split} de dégâts physiques à deux autres champions ennemis au plus dans un rayon de {radius} autour de la cible.',
'Pendant {long}, renforce de {amp} les compétences de base et les cumuls acquis. Ralentit de {slow} les ennemis dans un rayon de {area}. Les nouveaux cumuls sont appliqués à la fin.'),
'ru':('Ас','Фастбол','Замах','Играем!','Три аута','Идеальная игра',
'Бросает мяч, нанося {ad} физического урона.',
'Каждые {three} убийства или содействия навсегда повышают атаку и скорость атаки на {gain}. До {nine} зарядов.',
'На {short} скорость передвижения растёт на {speed}. Автоатаки наносят основной цели ещё {bonus} физического урона. Не действует на башни.',
'Восстанавливает {heal} ОЗ. В течение {long} автоатаки по чемпиону наносят по {split} физического урона ещё двум вражеским чемпионам в радиусе {radius} от цели.',
'На {long} усиливает обычные навыки и текущие заряды на {amp}. Замедляет врагов в радиусе {area} на {slow}. Новые заряды применяются после окончания эффекта.'),
'vi':('Tay Ném Át Chủ','Bóng Nhanh','Lấy Đà','Vào Trận!','Ba Lần Loại','Trận Đấu Hoàn Hảo',
'Ném bóng gây {ad} sát thương vật lý.',
'Cứ {three} lần hạ gục hoặc hỗ trợ, tăng vĩnh viễn {gain} công và tốc đánh. Tối đa {nine} cộng dồn.',
'Tăng {speed} tốc chạy trong {short}. Đòn đánh thường gây thêm {bonus} sát thương vật lý lên mục tiêu chính, trừ trụ.',
'Hồi {heal} máu. Trong {long}, đòn đánh thường trúng tướng địch gây {split} sát thương vật lý lên mỗi tướng địch khác trong bán kính {radius} quanh mục tiêu, tối đa 2 tướng.',
'Trong {long}, tăng {amp} hiệu quả kỹ năng thường và cộng dồn hiện có. Làm chậm {slow} kẻ địch trong bán kính {area}. Cộng dồn mới có hiệu lực khi kết thúc.')}
p=MOD/'text/champion.i18n';d=json.loads(p.read_text())
def span(s,col='ffce49'):return '<#'+col+'ff>'+str(s)+'<>'
def ad(n):return '<i#asset/base/ui/banpick/champion_stat_icon:ad_0>'+span(str(n)+'%','ff9028')
assert d.keys()==lines.keys()
for lang,(name,*seq) in lines.items():
    unit={'ko':'초','ja':'秒','zh-hans':'秒','zh-hant':'秒','fr':' s','vi':' giây','ru':' с'}.get(lang,'s')
    a=dict(ad=ad(100),three=span(3),nine=span(9),gain=span('3%','c0f363'),speed=span('15%','c0f363'),short=span('3'+unit),long=span('6'+unit),bonus=ad(24),split=ad(133),heal=span('150','81edac'),radius=span(30),amp=span('33%','c0f363'),area=span(50),slow=span('18%','ff9370'))
    d[lang]['skill_name']['original_ace']=dict(zip(('attack','passive','skill1','skill2','ult'),seq[:5],strict=True))
    d[lang]['description']['original_ace']={'name':name,**{k:t.format(**a) for k,t in zip(('attack','passive','skill','skill2','ult'),seq[5:],strict=True)}}
write(p,d)
