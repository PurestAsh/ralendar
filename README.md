

Archlinux 打包
CARGO_NET_GIT_FETCH_WITH_CLI=true pkgctl build
makechrootpkg -c -r $CHROOT

依赖
noto fonts

月视图的时候，应该把当前这个月每天的事件都缓存起来。
月视图的时候，应该一次查询一个月的所有事件。然后再延迟更新给UI
而不是每渲染一次日单元格都从数据读取一次。这样就能把请求数从30次变成一次。

每个区域的UI的Enity的根要分来开，而不是都在一个树下。
可是拆开之后，各个UI之间又不是完全独立的。
一种拆分的方式A：使用一个共享MODEL. 所有部分UI都观察这个model。
但是方式A又会产生一个：model是一个大model.其他UI可能只关心model的部分值。
就会导致过度通知和可能的无效刷新。
另一种方式B:把大model拆分成小model。
另一种方式C:依然使用大model。然后让过度通知存在，
但是各UI先比较自己关注的值是否更新了。
目前来看，方式B性能更优。


我现在不应该碰view的缓存，我先使用普通的entity和声明式render正常写，
把不必要的数据库访问降到最少，在考虑优化缓存。