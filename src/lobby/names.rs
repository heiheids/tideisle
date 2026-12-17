//! 角色名是完整昵称，按语言等概率抽样。
use std::sync::LazyLock;

const ZH: &str = "
听涛 小满 阿屿 青禾 星野 云帆 木棉 南风 初晴 白露 海棠 小溪
知夏 听雨 沐风 云舟 望舒 洛川 舒桐 闻溪 林晚 小鹿
春晓 新芽 木槿 清和 采薇 柳青 知春 暖阳 念安 星河
阿舟 书禾 小舟 向晴 阿岚 远帆 明月 小松 沈星 长风
栀子 浅夏 安然 时雨 清欢 雨桐 山月 海蓝 南星 竹影
小雨 轻舟 云溪 岁安 闻舟 橙子 亦凡 溪午 明朗 江枫
星澜 言秋 简宁 竹青 秋白 青山 墨白 月白 风眠 初一
阿浪 岚音 一苇 芊芊 晓晴 临川 清野 沐晴 涛声 雪晴
明川 秋水 雨霖 桐生 风铃 七月 小茉 飞羽 立夏 落星
青杉 小荷 迎春 松子 江雪 若溪 野渡 春生 阿鲤 沐晨
阿茶 沈舟 听雪 小渔 书言 叶澄 千寻 小白 明溪 山海
小七 云生 木子 初阳 小贝 阿南 秋实 石竹 子衿 青竹
云舒 阿木 鹿鸣 雪松 暮雨 小鱼 阿诺 晚晴 小葵 惊蛰
桑榆 阿松 江南 归帆 月初 星落 半夏 知秋 远山 沐阳
林深 榛子 春雨 冬青 山竹 晨曦 橘子 青柠 以宁 望海
白帆 安安 逐浪 溪云 柚子 林海 南枝 折柳 柏舟 小北
小石头 陈小麦 苏木 唐果 盛夏 小树 江小川 叶知南 小椿 陆小满
晴川 顾言 安歌 柳如烟 江潮 陈小舟 沈知远 许清风 林初雪 何以安
阿珊 晴岚 沈青禾 松风 秦川 苗苗 林知夏 季风 萧然 静海
林鹿 云雀 周星河 宋小雨 林微风 叶青山 秋叶 萤火 柳依依 小棠
小海星 青黛 晚风 时安 悠然 暮云 唐小梨 潮生 江远 小桃
黎明 小螺号 安澜 落羽 乔木 向阳 海盐 小橘 夏至 米粒
云起 归舟 星辰 陈晓海 思远 柠檬 沐白 鱼丸 芦苇 海风
青栀 宁夏 小川 小团子 松果 云深 沐雨 方舟 竹笙 江澜
青鱼 陆离 叶子 乘风 北辰 白鹭 南柯 若水 海月 岁岁
小棉花 霜降 星晴 夜航 晨星 海燕 星尘 初霜 天青 潮汐
阿星 小鲸 宁远 锦鲤 谷雨 春泥 芋圆 寻夏 微澜 清泉
云朵 冬至 九月 青岚 雨生 暮雪 风清 阿竹 知遥 夏天
明辉 晨露 长歌 小叶子 雁归 晚霞 知暖 南歌 阿森 迎风
望远 小蓝 小虎 松雪 夏蝉 晓风 杏子 芒种 晴空 听潮
阿黎 微风 秋枫 阿麦 小雪 灯火 细雨 木鱼 初见 星光
小船长 小海鸥 远航 安宁 雨点 小薄荷 栗子 小云朵 景明 晓星
";
const EN: &str = "
Mira Finch Koa Reef Sunny Cove Pearl Robin Sky Coral Luna Ash
Ada Aiden Alice Amber Andrew Annie Arlo Arthur Aspen Avery
Bailey Bea Ben Blake Bonnie Brooke Brooks Byron Belle Blair
Cameron Caleb Cara Celia Chase Charlie Clara Cody Connor Cyrus
Daisy Dale Daniel Daphne Dean Delia Devon Diana Drew Dylan
Eden Eli Elise Ella Elliott Elsie Ember Emery Emma Ethan
Faith Felix Fern Finn Flora Flynn Frances Fred Freya Frost
Gale Gabriel Gemma George Georgia Gill Grace Graham Gwen Gus
Harper Hazel Heath Heidi Henry Holly Hope Hugo Hunter Harry
Iris Ian Ivy Isla Ivor Isaac Irene Ingrid Ida Isabel
Jack Jade Jamie Jasper Jay Jean Jesse Joel Jordan Jude
Kai Kate Keira Kelly Kieran Kit Kyle Kara Ken Kim
Lark Leo Leah Lily Logan Louis Lucy Luca Lyra Levi
Mae Maya Max Miles Milo Mina Morgan Moss Maeve Mason
Nell Nate Nico Nina Noah Nolan Nora Nova Neil Naomi
Oakley Olive Oliver Olivia Opal Orion Oscar Owen Otto Ollie
Paige Parker Pax Penny Perry Phoebe Piper Poppy Quinn Quincy
Rain Ray Reed Riley River Rose Rowan Ruby Ryan Rory
Sage Sam Sawyer Sierra Skye Stella Summer Sydney Simon Seth
Theo Tess Thomas Toby Tom Trent Troy Tyler Tara Tim
Vera Violet Wade Wren Willow Wyatt Zane Zoe Wendy Victor
Aaron Abigail Adrian Alex Amy Andy April Ariel Atlas Aurora
Basil Beck Bella Benji Billie Briar Bruno Brynn Bennett Beau
Cassie Casey Cecil Chloe Claire Cleo Cliff Colby Cole Cora
Darcy Dawn Demi Dexter Dora Drake Dove Dustin Eddie Edward
Elaine Eliza Ellis Erin Eva Eve Ezra Faye Frank Frankie
Gavin Gem Greta Hallie Hank Hannah Harley Hector Helen Heidiann
Indigo Ivan Jason Jasmine Jenny Jeremy Jill Joan Joey June
Kayla Keith Kendall Kevin Lana Lane Laurel Lena Leon Liam
Lola Lucas Luke Mabel Maggie Marco Marcus Marie Marley Mia
Molly Nadia Natalie Nelson Oscarina Otis Percy Petra Peter Phoenix
Rachel Robinia Ronan Sasha Scott Shane Sophie Theolette Tobyas Zack
";

static HEROES: LazyLock<[Vec<&str>; 2]> =
    LazyLock::new(|| [ZH, EN].map(|s| s.split_whitespace().collect()));
/// 丢掉不满一组的余数，再跳过当前名字对应的索引，避免把它的概率转给下一项。
fn pick<T: AsRef<str>>(pool: &[T], previous: &str, mut roll: impl FnMut() -> u32) -> usize {
    let skip = pool
        .iter()
        .position(|s| s.as_ref().eq_ignore_ascii_case(previous.trim()));
    let n = (pool.len() - usize::from(skip.is_some())) as u32;
    let threshold = n.wrapping_neg() % n;
    loop {
        let x = roll();
        if x >= threshold {
            let i = (x % n) as usize;
            return i + usize::from(skip.is_some_and(|j| i >= j));
        }
    }
}
fn roll() -> u32 {
    getrandom::u32().unwrap_or_else(|_| macroquad::rand::rand())
}
pub(super) fn hero(en: bool, previous: &str) -> &'static str {
    let pool = &HEROES[en as usize];
    pool[pick(pool, previous, roll)]
}

#[test]
fn distinct_pool_per_language() {
    for pool in HEROES.iter() {
        let unique: std::collections::HashSet<_> =
            pool.iter().map(|s| s.to_ascii_lowercase()).collect();
        assert!(unique.len() >= 300);
        assert!(pool.iter().all(|s| s.chars().count() <= super::MAX_NAME));
        assert_eq!(unique.len(), pool.len());
        for &old in pool {
            assert_ne!(pool[pick(pool, old, || u32::MAX)], old);
        }
    }
}
