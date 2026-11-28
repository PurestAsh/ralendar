

Archlinux 打包
CARGO_NET_GIT_FETCH_WITH_CLI=true pkgctl build
makechrootpkg -c -r $CHROOT

依赖
noto fonts

月视图的时候，应该把当前这个月每天的事件都缓存起来。
月视图的时候，应该一次查询一个月的所有事件。然后再延迟更新给UI
而不是每渲染一次日单元格都从数据读取一次。这样就能把请求数从30次变成一次。