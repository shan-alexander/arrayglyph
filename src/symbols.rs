//! The symbol notation: [`ag!`](crate::ag), one macro for a whole array
//! expression.
//!
//! See [`ag!`](crate::ag) for the symbol table, the precedence rules, and
//! examples.

#[macro_export]
#[doc(hidden)]
macro_rules! __ag {
    // A token muncher with its own stack. Every rule is one step of
    // recursion, so an operand costs two steps: one to read it and one to
    // read the operator after it.
    //
    // `$k` says who wants the next operand:
    //   [@bin [sum] [product] [left-of-@] after]
    //       an expression in progress. `sum` and `product` are the Rust
    //       tokens written so far; Rust itself applies their precedence.
    //       `after` is [] at the top, or [@grp ..] inside brackets.
    //   [@pfx k [before] [after]]
    //       a prefix symbol waiting for its operand.

    // ---------- prefix symbols ----------
    (@pre $k:tt + # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumsum::<1>()]] $($t)*)
    };
    (@pre $k:tt + # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumsum::<0>()]] $($t)*)
    };
    (@pre $k:tt + # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.sum::<1>()]] $($t)*)
    };
    (@pre $k:tt + # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.sum::<0>()]] $($t)*)
    };
    (@pre $k:tt > # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummax::<1>()]] $($t)*)
    };
    (@pre $k:tt > # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummax::<0>()]] $($t)*)
    };
    (@pre $k:tt > # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.max::<1>()]] $($t)*)
    };
    (@pre $k:tt > # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.max::<0>()]] $($t)*)
    };
    (@pre $k:tt < # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummin::<1>()]] $($t)*)
    };
    (@pre $k:tt < # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummin::<0>()]] $($t)*)
    };
    (@pre $k:tt < # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.min::<1>()]] $($t)*)
    };
    (@pre $k:tt < # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.min::<0>()]] $($t)*)
    };
    (@pre $k:tt * # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumprod::<1>()]] $($t)*)
    };
    (@pre $k:tt * # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumprod::<0>()]] $($t)*)
    };
    (@pre $k:tt * # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.prod::<1>()]] $($t)*)
    };
    (@pre $k:tt * # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.prod::<0>()]] $($t)*)
    };
    (@pre $k:tt - # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<1>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt - # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<0>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt - # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<1>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt - # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<0>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt / # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<1>($crate::op::Div)]] $($t)*)
    };
    (@pre $k:tt / # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<0>($crate::op::Div)]] $($t)*)
    };
    (@pre $k:tt / # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<1>($crate::op::Div)]] $($t)*)
    };
    (@pre $k:tt / # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<0>($crate::op::Div)]] $($t)*)
    };

    // `->#x` lexes as `->` then `#`: it is a minus applied to `>#x`.
    (@pre $k:tt -> # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [-] []] > # $($t)*)
    };
    (@pre $k:tt ~ $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.transpose()]] $($t)*)
    };
    (@pre $k:tt - $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [-] []] $($t)*)
    };
    (@pre $k:tt # $($t:tt)*) => {
        $crate::__ag!(@bad "`#` must follow one of + * - / > <")
    };
    (@pre $k:tt $op:tt # $($t:tt)*) => {
        $crate::__ag!(@bad concat!("`", stringify!($op), "#` is not a symbol"))
    };
    // Rust's other unary operators, which also come before the operand.
    (@pre $k:tt & mut $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [&mut] []] $($t)*)
    };
    (@pre $k:tt & $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [&] []] $($t)*)
    };
    (@pre $k:tt ! $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [!] []] $($t)*)
    };
    (@pre $k:tt * $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [*] []] $($t)*)
    };

    // ---------- operands ----------
    // A bracket is read by a macro call of its own, so its tokens do not
    // count towards the recursion depth of what follows it.
    //
    // Under a reduction or scan it may stay a lazy expression. A call or
    // index after the bracket binds first and needs an array, as does `~`.
    (@pre [@pfx $k:tt [] [.transpose()]] ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@post [@pfx $k [] [.transpose()]] [$crate::__ag!(@in group $($g)*)] $($t)*)
    };
    (@pre [@pfx $k:tt [] [$($s:tt)+]] ( $($g:tt)* ) . $($t:tt)*) => {
        $crate::__ag!(@post [@pfx $k [] [$($s)+]] [$crate::__ag!(@in group $($g)*)] . $($t)*)
    };
    (@pre [@pfx $k:tt [] [$($s:tt)+]] ( $($g:tt)* ) ? $($t:tt)*) => {
        $crate::__ag!(@post [@pfx $k [] [$($s)+]] [$crate::__ag!(@in group $($g)*)] ? $($t)*)
    };
    (@pre [@pfx $k:tt [] [$($s:tt)+]] ( $($g:tt)* ) ( $($a:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@post [@pfx $k [] [$($s)+]] [$crate::__ag!(@in group $($g)*)] ( $($a)* ) $($t)*)
    };
    (@pre [@pfx $k:tt [] [$($s:tt)+]] ( $($g:tt)* ) [ $($a:tt)* ] $($t:tt)*) => {
        $crate::__ag!(@post [@pfx $k [] [$($s)+]] [$crate::__ag!(@in group $($g)*)] [ $($a)* ] $($t)*)
    };
    (@pre [@pfx $k:tt [] [$($s:tt)+]] ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@post [@pfx $k [] [$($s)+]] [$crate::__ag!(@in lazy $($g)*)] $($t)*)
    };
    (@pre $k:tt ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@post $k [$crate::__ag!(@in group $($g)*)] $($t)*)
    };
    (@in $w:ident $($g:tt)*) => {
        $crate::__ag!(@fzlen [[x x x x x x x x x x x x] $w [$($g)*]] $($g)*)
    };
    (@pre $k:tt [ $($g:tt)* ] $($t:tt)*) => {
        $crate::__ag!(@open [@g $k [] [] [$($t)*]] $($g)*)
    };
    // Braces hold ordinary Rust, passed through untouched.
    (@pre $k:tt { $($g:tt)* } $($t:tt)*) => {
        $crate::__ag!(@post $k [{ $($g)* }] $($t)*)
    };
    (@pre $k:tt :: $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [:: $i] $($t)*)
    };
    (@pre $k:tt $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [$i] $($t)*)
    };
    (@pre $k:tt $l:literal $($t:tt)*) => {
        $crate::__ag!(@post $k [$l] $($t)*)
    };
    (@pre $k:tt @ $($t:tt)*) => {
        $crate::__ag!(@bad "`@` needs a left operand")
    };
    (@pre $k:tt) => {
        $crate::__ag!(@bad "a value is missing")
    };
    (@pre $k:tt $x:tt $($t:tt)*) => {
        $crate::__ag!(@bad concat!("unexpected `", stringify!($x), "`"))
    };

    // ---------- postfix: binds tighter than any prefix ----------
    (@post $k:tt [$($v:tt)*] . $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* . $i] $($t)*)
    };
    // A tuple index. It must stay a plain token: a `literal` fragment
    // is not accepted after a dot.
    (@post $k:tt [$($v:tt)*] . $l:tt $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* . $l] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] :: $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* :: $i] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] :: < $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* :: <] [] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] ? $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* ?] $($t)*)
    };
    // A macro call such as `vec![..]`: its contents are left alone.
    (@post $k:tt [$($v:tt)*] ! ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* ! ( $($g)* )] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] ! [ $($g:tt)* ] $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* ! [ $($g)* ]] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@open [@g $k [$($v)*] () [$($t)*]] $($g)*)
    };
    (@post $k:tt [$($v:tt)*] [ $($g:tt)* ] $($t:tt)*) => {
        $crate::__ag!(@open [@g $k [$($v)*] [] [$($t)*]] $($g)*)
    };

    // ---------- the operand is complete ----------
    (@post [@pfx $k:tt [$($a:tt)*] [$($b:tt)*]] [$($v:tt)*] $($t:tt)*) => {
        $crate::__ag!(@post $k [$($a)* ($($v)*) $($b)*] $($t)*)
    };
    // It is the right side of `@`.
    (@post [@bin $s:tt $p:tt [$($l:tt)+] $after:tt] [$($v:tt)*] $($t:tt)*) => {
        $crate::__ag!(@post [@bin $s $p [] $after] [($($l)+).matmul(&($($v)*))] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] @ $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [] [$($p)* $($v)*] $after] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] * $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [$($p)* $($v)* *] [] $after] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] / $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [$($p)* $($v)* /] [] $after] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] % $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [$($p)* $($v)* %] [] $after] $($t)*)
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] $after:tt] [$($v:tt)*] + $($t:tt)*) => {
        $crate::__ag!(@pre [@bin [$($s)* $($p)* $($v)* +] [] [] $after] $($t)*)
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] $after:tt] [$($v:tt)*] - $($t:tt)*) => {
        $crate::__ag!(@pre [@bin [$($s)* $($p)* $($v)* -] [] [] $after] $($t)*)
    };
    // `a ->#b` is `a - >#b`.
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] $after:tt] [$($v:tt)*] -> $($t:tt)*) => {
        $crate::__ag!(@pre [@bin [$($s)* $($p)* $($v)* -] [] [] $after] > $($t)*)
    };
    // End of the whole expression.
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] []] [$($v:tt)*]) => {
        $($s)* $($p)* $($v)*
    };
    // End of one item inside brackets: the last one, or one before `,` or `;`.
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] [@grp $g:tt [$($done:tt)*]]] [$($v:tt)*]) => {
        $crate::__ag!(@close $g [$($done)* $($s)* $($p)* $($v)*])
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] [@grp $g:tt [$($done:tt)*]]] [$($v:tt)*] , $($t:tt)*) => {
        $crate::__ag!(@item $g [$($done)* $($s)* $($p)* $($v)* ,] $($t)*)
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] [@grp $g:tt [$($done:tt)*]]] [$($v:tt)*] ; $($t:tt)*) => {
        $crate::__ag!(@item $g [$($done)* $($s)* $($p)* $($v)* ;] $($t)*)
    };
    (@post $k:tt $v:tt $x:tt $($t:tt)*) => {
        $crate::__ag!(@bad concat!("unexpected `", stringify!($x $($t)*), "`"))
    };

    // ---------- turbofish: copy up to the matching `>` ----------
    (@turbo $k:tt [$($v:tt)*] [] > $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* >] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [] >> $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* >] > $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [<] >> $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* >>] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [< < $($d:tt)*] >> $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* >>] [$($d)*] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [< $($d:tt)*] > $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* >] [$($d)*] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [$($d:tt)*] < $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* <] [< $($d)*] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] $d:tt $x:tt $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* $x] $d $($t)*)
    };

    // ---------- brackets: each comma-separated item is an expression ----------
    // `$g` is [@g k [callee] bracket-kind [tokens-after]].
    (@open $g:tt) => {
        $crate::__ag!(@close $g [])
    };
    (@open $g:tt $($t:tt)+) => {
        $crate::__ag!(@pre [@bin [] [] [] [@grp $g []]] $($t)+)
    };
    // After a separator: a trailing comma ends the list.
    (@item $g:tt [$($done:tt)*]) => {
        $crate::__ag!(@close $g [$($done)*])
    };
    (@item $g:tt $done:tt $($t:tt)+) => {
        $crate::__ag!(@pre [@bin [] [] [] [@grp $g $done]] $($t)+)
    };
    (@close [@g $k:tt [$($v:tt)*] () [$($t:tt)*]] [$($in:tt)*]) => {
        $crate::__ag!(@post $k [$($v)* ($($in)*)] $($t)*)
    };
    (@close [@g $k:tt [$($v:tt)*] [] [$($t:tt)*]] [$($in:tt)*]) => {
        $crate::__ag!(@post $k [$($v)* [$($in)*]] $($t)*)
    };

    // ---------- one loop: is the bracketed expression simple enough? ----
    // Simple means names, fields, paths and literals, each perhaps with
    // `&`, joined by `+ - * / %`, unary minus and brackets. None of these
    // has a side effect, so wrapping them cannot reorder anything. At the
    // first other token the whole bracket is read the ordinary way.
    //
    // A bracket that is not fused costs the parser extra recursion, so only
    // short brackets are tried: at most 16 tokens at the top, and 12
    // operands, brackets and minus signs in all.
    //
    //   @fz   [budget what group] [stack] [written] [marks] tokens
    //   @fzop the same, with the operand just read, which may still grow
    //
    // `what` is `lazy` for a bracket under a reduction or scan, `group` for any
    // other bracket and `all` for a whole `ag!` call. The marks are one `op`
    // per operator, then each operand again in `( )`.
    (@fzlen $c:tt $t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt $t8:tt $t9:tt $t10:tt $t11:tt $t12:tt $t13:tt $t14:tt $t15:tt $($t:tt)+) => {
        $crate::__ag!(@fzno $c)
    };
    (@fzlen $c:tt $($g:tt)*) => {
        $crate::__ag!(@fz $c [] [] [] $($g)*)
    };
    (@fz [[x $($b:tt)*] $($c:tt)*] $s:tt [$($a:tt)*] [$($h:tt)*] - $($t:tt)*) => {
        $crate::__ag!(@fz [[$($b)*] $($c)*] $s [$($a)* -] [op $($h)*] $($t)*)
    };
    (@fz [[x $($b:tt)*] $($c:tt)*] [$($s:tt)*] $a:tt $h:tt ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@fz [[$($b)*] $($c)*] [[$a [$($t)*]] $($s)*] [] $h $($g)*)
    };
    (@fz $c:tt $s:tt $a:tt $h:tt & mut $($t:tt)*) => {
        $crate::__ag!(@fzno $c)
    };
    (@fz [[x $($b:tt)*] $($c:tt)*] $s:tt $a:tt $h:tt & $i:ident $($t:tt)*) => {
        $crate::__ag!(@fzop [[$($b)*] $($c)*] $s $a $h [& $i] $($t)*)
    };
    (@fz [[x $($b:tt)*] $($c:tt)*] $s:tt $a:tt $h:tt $i:ident $($t:tt)*) => {
        $crate::__ag!(@fzop [[$($b)*] $($c)*] $s $a $h [$i] $($t)*)
    };
    (@fz [[x $($b:tt)*] $($c:tt)*] $s:tt [$($a:tt)*] $h:tt $l:literal $($t:tt)*) => {
        $crate::__ag!(@fzop [[$($b)*] $($c)*] $s [$($a)* $l] $h [] $($t)*)
    };
    (@fz $c:tt $($rest:tt)*) => {
        $crate::__ag!(@fzno $c)
    };

    // A method call or a longer path ending in a call is not simple.
    (@fzop $c:tt $s:tt $a:tt $h:tt [$($p:tt)+] . $f:ident ( $($x:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@fzno $c)
    };
    (@fzop $c:tt $s:tt $a:tt $h:tt [$($p:tt)+] . $f:ident :: $($t:tt)*) => {
        $crate::__ag!(@fzno $c)
    };
    (@fzop $c:tt $s:tt $a:tt $h:tt [$($p:tt)+] . $f:tt $($t:tt)*) => {
        $crate::__ag!(@fzop $c $s $a $h [$($p)+ . $f] $($t)*)
    };
    (@fzop $c:tt $s:tt $a:tt $h:tt [$($p:tt)+] :: $i:ident $($t:tt)*) => {
        $crate::__ag!(@fzop $c $s $a $h [$($p)+ :: $i] $($t)*)
    };
    (@fzop $c:tt $s:tt [$($a:tt)*] $h:tt $p:tt + $($t:tt)*) => {
        $crate::__ag!(@fzput $c $s [$($a)*] $h $p [+] $($t)*)
    };
    (@fzop $c:tt $s:tt [$($a:tt)*] $h:tt $p:tt - $($t:tt)*) => {
        $crate::__ag!(@fzput $c $s [$($a)*] $h $p [-] $($t)*)
    };
    (@fzop $c:tt $s:tt [$($a:tt)*] $h:tt $p:tt * $($t:tt)*) => {
        $crate::__ag!(@fzput $c $s [$($a)*] $h $p [*] $($t)*)
    };
    (@fzop $c:tt $s:tt [$($a:tt)*] $h:tt $p:tt / $($t:tt)*) => {
        $crate::__ag!(@fzput $c $s [$($a)*] $h $p [/] $($t)*)
    };
    (@fzop $c:tt $s:tt [$($a:tt)*] $h:tt $p:tt % $($t:tt)*) => {
        $crate::__ag!(@fzput $c $s [$($a)*] $h $p [%] $($t)*)
    };
    // The end of an inner bracket: go back to what was around it.
    (@fzop $c:tt [[[$($a0:tt)*] [$($t:tt)*]] $($s:tt)*] [$($a:tt)*] $h:tt []) => {
        $crate::__ag!(@fzop $c [$($s)*] [$($a0)* ($($a)*)] $h [] $($t)*)
    };
    (@fzop $c:tt [[[$($a0:tt)*] [$($t:tt)*]] $($s:tt)*] [$($a:tt)*] [$($h:tt)*] [$($p:tt)+]) => {
        $crate::__ag!(@fzop $c [$($s)*] [$($a0)* ($($a)* $crate::__ag!(@lift $($p)+))] [$($h)* ($($p)+)] [] $($t)*)
    };
    // The end of a bracket under a reduction. With no operator there is
    // nothing to fuse, and wrapping a lone array would move what is now only
    // borrowed.
    (@fzop [$b:tt lazy $g:tt] [] [$($a:tt)*] [op $($h:tt)*] []) => {
        ($($a)*)
    };
    (@fzop [$b:tt lazy $g:tt] [] [$($a:tt)*] [op $($h:tt)*] [$($p:tt)+]) => {
        ($($a)* $crate::__ag!(@lift $($p)+))
    };
    (@fzop [$b:tt lazy $g:tt] $($rest:tt)*) => {
        $crate::__ag!(@fzno [$b lazy $g])
    };
    // The end of anything else, whose value is needed as an array. One
    // operator alone is one loop already, and can reuse the storage of an
    // owned left operand.
    (@fzop $c:tt [] [$($a:tt)*] [op op $($h:tt)*] []) => {
        $crate::__ag!(@eval [$($h)*] $($a)*)
    };
    (@fzop $c:tt [] [$($a:tt)*] [op op $($h:tt)*] [$($p:tt)+]) => {
        $crate::__ag!(@eval [$($h)* ($($p)+)] $($a)* $crate::__ag!(@lift $($p)+))
    };
    (@fzop $c:tt $($rest:tt)*) => {
        $crate::__ag!(@fzno $c)
    };
    (@fzput $c:tt $s:tt [$($a:tt)*] [$($h:tt)*] [] [$o:tt] $($t:tt)*) => {
        $crate::__ag!(@fz $c $s [$($a)* $o] [op $($h)*] $($t)*)
    };
    (@fzput $c:tt $s:tt [$($a:tt)*] [$($h:tt)*] [$($p:tt)+] [$o:tt] $($t:tt)*) => {
        $crate::__ag!(@fz $c $s [$($a)* $crate::__ag!(@lift $($p)+) $o] [op $($h)* ($($p)+)] $($t)*)
    };
    (@fzno [$b:tt all [$($g:tt)*]]) => {
        $crate::__ag!(@pre [@bin [] [] [] []] $($g)*)
    };
    (@fzno [$b:tt $w:ident [$($g:tt)*]]) => {
        $crate::__ag!(@open [@g [@bin [] [] [] []] [] () []] $($g)*)
    };
    // An array becomes a lazy leaf; anything else is returned as it was.
    // The call around the block matters: rustc rejects two unary minuses in a
    // row in front of a bare block.
    (@lift $($p:tt)+) => {
        $crate::__fuse::operand({
            #[allow(unused_imports)]
            use $crate::__fuse::PlainKind as _;
            let value = $($p)+;
            let probe = $crate::__fuse::Probe(value);
            probe.kind().lift(probe.0)
        })
    };

    // The value of a whole call, given its operands `(…)` once more. If one is
    // an array the value is an expression to evaluate; if not, it is returned
    // as it was.
    (@eval [$(op)* $(($($p:tt)+))*] $($e:tt)+) => {{
        #[allow(unused_imports)]
        use $crate::__fuse::SeenPlain as _;
        let seen = $crate::__fuse::NoArray;
        $(let seen = $crate::__fuse::Seen(&$($p)+).or(seen);)*
        seen.eval($($e)+)
    }};

    // ---------- errors ----------
    (@bad $m:expr) => {
        ::core::compile_error!(::core::concat!("ag!: ", $m, ". ", $crate::__ag!(@help)))
    };
    (@help) => {
        "Symbols: +# *# -# /# ># <# reduce down columns, '#.' along rows, '#:' and '#:.' are running results, ~ transposes, @ is the matrix product. Also Rust's + - * / %, unary - ! & *, calls, fields, indexing and ?. Put any other Rust inside { }"
    };
}

/// Writes a whole array expression in short ASCII symbols.
///
/// `ag!(…)` takes one expression and expands it, at compile time, into the
/// typed method calls you could write by hand, or, under a reduction or
/// scan, into [one loop](#one-loop) that gives the same result. Nothing is
/// parsed at run time, and the expansion does no allocation or copy beyond
/// what those methods do. Shapes stay in the type, so a shape mismatch is
/// still a compile error.
///
/// The name is short, like the notation, and is the crate's initials.
///
/// # Symbols
///
/// `#` marks a reduction, and the character before it names the function.
/// With no suffix it runs **down the columns** (axis 0, `R × C → 1 × C`).
/// `#.` runs **along the rows** (axis 1, `R × C → R × 1`). `#:` is a running
/// result (a scan) down the columns, and `#:.` along the rows. A scan keeps
/// the shape.
///
/// | function | down columns | along rows | running, down | running, along |
/// |---|---|---|---|---|
/// | sum | `+#x` | `+#.x` | `+#:x` | `+#:.x` |
/// | product | `*#x` | `*#.x` | `*#:x` | `*#:.x` |
/// | maximum | `>#x` | `>#.x` | `>#:x` | `>#:.x` |
/// | minimum | `<#x` | `<#.x` | `<#:x` | `<#:.x` |
/// | subtract | `-#x` | `-#.x` | `-#:x` | `-#:.x` |
/// | divide | `/#x` | `/#.x` | `/#:x` | `/#:.x` |
///
/// Each one is the method you would call: `x.sum::<0>()`, `x.prod::<1>()`,
/// `x.cummax::<0>()` and so on. There is no named method for subtract and
/// divide, so `-#x` is `x.reduce_axis::<0>(Sub)` and `/#:.x` is
/// `x.scan_axis::<1>(Div)`.
///
/// Every reduction is a **left fold**, the same as [`reduce!`](crate::reduce):
/// `-#.` of `a b c` is `(a - b) - c`, and `/#.` is `(a / b) / c`. APL folds
/// from the right; this crate does not. A scan keeps every step of the same
/// fold: `-#:.` of `a b c` is `a`, `a - b`, `(a - b) - c`.
///
/// | symbol | meaning | expands to |
/// |---|---|---|
/// | `~x` | transpose | `x.transpose()` |
/// | `x @ y` | matrix product | `x.matmul(&y)` |
/// | `+ - * / %` | elementwise, or with a scalar on the right | unchanged Rust |
///
/// # Precedence
///
/// From tightest to loosest:
///
/// 1. calls, fields, indexing and `?`: `x.f()`, `x[i]`;
/// 2. prefixes: the reductions, `~`, and Rust's unary `-`, `!`, `&`, `*`;
/// 3. `*`, `/`, `%` and `@`, left to right;
/// 4. `+` and `-`, left to right.
///
/// So a prefix applies to the whole call after it, as Rust's unary minus
/// does: `+#x.f()` is `x.f().sum::<0>()`, and to call `f` on the sum write
/// `(+#x).f()`. In particular the scalar from a `1 × 1` result is
/// `(+#.v).item()`. `x @ y * z` is `(x @ y) * z`, and `z * x @ y` is
/// `(z * x) @ y`.
///
/// A symbol after an operand needs its own operator: `a - +#b`, not
/// `a +#b`, which is an error.
///
/// Spaces between symbol characters don't matter (`> # x` is `>#x`). Edition
/// 2024 reserves `##` and an identifier glued to `#`, such as `x#`, so
/// neither is part of the notation.
///
/// # What else may appear
///
/// Literals, paths, fields, method and function calls (with turbofish),
/// indexing, array literals, parentheses, macro calls such as `vec![..]`, and
/// the operators above. Items inside brackets are read as notation too, except
/// inside a macro call, whose contents are passed through. Anything else (comparisons, `as`, closures, ranges, blocks) goes inside
/// `{ }`, which is passed to Rust untouched: `ag!(x.map({|v| v * v}))`.
///
/// # Ownership
///
/// The expansion is ordinary Rust, so ownership works as usual. Reductions,
/// `~` and `@` only borrow. `+ - * / %` and unary `-` **take** their array
/// operands. Put `&` on the ones you want to keep: `&x - &y`. Owned and
/// borrowed arrays mix, so `&x - &y - &z` works.
///
/// # Axes and shapes
///
/// A vector is `1 × N`, so its axis 0 has length 1, and reducing or
/// scanning a length-1 axis is a compile error. Use the row forms for a
/// vector: `+#.v`, `+#:.v`.
///
/// `>#.x - <#.x` works because both sides reduce along the rows and both
/// are `R × 1`. `>#x - <#.x` is `1 × C` minus `R × 1`, a compile error unless
/// both are `1 × 1`.
///
/// # One loop
///
/// A reduction or scan of a bracketed elementwise expression computes each
/// element as it is needed, without building the intermediate arrays.
/// `+#((x - y) * x + y)` makes one `1 × C` result and no `R × C` array.
///
/// ```
/// use arrayglyph::{ag, Array};
///
/// let x = Array::from_rows([[1.0_f64, 2.0], [3.0, 4.0]]);
/// let y = Array::from_rows([[0.5_f64, 0.5], [0.5, 0.5]]);
/// let one_loop = ag!(+#((&x - &y) * &x + &y));
/// let by_methods = (&(&(&x - &y) * &x) + &y).sum::<0>();
/// assert_eq!(one_loop, by_methods);
/// ```
///
/// A whole `ag!` call that is such an expression is one loop as well, once it
/// has two operators. `ag!((&x - &y) * &x + &y)` makes one new array. When the
/// leftmost operand is owned, as in `ag!((x - &y) * 2.0)`, the result is
/// written over it and no array is made. The same goes for a bracket anywhere
/// else: `~((&x - &y) * &x)` and `((&x - &y) * &x) @ z` fill the bracket in
/// one loop, then transpose or multiply it.
///
/// The values are the same bit for bit: each element is computed the same
/// way and folded in the same order. Every operand is evaluated once, left
/// to right, and is moved or borrowed as written. A scan builds its result
/// array and nothing else.
///
/// The bracket, or the whole call, is fused only when everything in it is a name, a field or
/// path (`self.x`, `consts::X`), or a literal, each perhaps with `&`, joined
/// by `+ - * / %`, unary `-` and more brackets, with at least one of those
/// operators. It must also be short: at most 16 tokens between the outer
/// brackets or in the call (`&x` is two), and at most 12 operands, inner brackets and
/// minus signs in all.
///
/// Everything else runs as separate method calls, one array per step:
///
/// - an elementwise expression without brackets of its own beside something
///   that is not simple, as in `x * y - z + +#w` or an argument of a call;
/// - a bracket holding a call, an index, `@`, `~`, a symbol, `{ }`, `!`,
///   `?`, `as`, `&mut`, a dereference, a turbofish, an array literal or a
///   path that starts with `::`;
/// - a longer bracket.
///
/// A reduction joins the loop of its bracket only when it stands right before
/// it and nothing binds first. `+#-((x - y) * x)` and `+#((x - y) * x).f()`
/// fill the bracket in one loop and then go on with that array.
///
/// The matrix product `@` always builds its result.
///
/// Two things can tell the difference. An element type whose operators have
/// side effects sees them called element by element instead of array by
/// array, and where two different integer operations would overflow, the
/// panic may name the other one. An operand of your own type, with its own
/// operator against [`Array`](crate::Array), cannot join a fused bracket: put that part
/// in `{ }`.
///
/// A shape mismatch inside a fused bracket names both shapes:
///
/// ```compile_fail,E0277
/// use arrayglyph::{ag, Array};
/// let x = Array::<f64, 2, 3>::splat(1.0);
/// let y = Array::<f64, 3, 2>::splat(1.0);
/// let _ = ag!(+#(x - y)); // ag!: shape mismatch: Shape<2, 3> against Shape<3, 2>
/// ```
///
/// An operand written without `&` is still moved:
///
/// ```compile_fail,E0382
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1.0_f64, 2.0], [3.0, 4.0]]);
/// let _ = ag!(+#(x - 1.0));
/// let _ = x.shape();
/// ```
///
/// # Very long expressions
///
/// The macro reads one or two tokens per step, and Rust stops a macro after
/// 128 steps by default. In one flat chain such as `a + b + …` that is room
/// for about 60 plain operands, 30 with a prefix (`&a`, `+#a`), 40 matrices
/// joined by `@`, 14 written as method calls (`a.sum::<0>()`), or 50
/// bracketed pairs (`(&a * &b)`), since a bracket is read separately and
/// counts as one operand. A single long bracket holds about 50 plain
/// operands, or 25 with a prefix. Past that the compiler says "recursion
/// limit reached": split the expression with a `let`, or add
/// `#![recursion_limit = "256"]` to your crate.
///
/// # Examples
///
/// Give float literals a type (`1.0_f64`) when an array meets a scalar:
/// both `f32` and `f64` would fit otherwise.
///
/// ```
/// use arrayglyph::{ag, Array};
///
/// let x = Array::from_rows([[1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]]);
/// assert_eq!(ag!(+#x / 2.0).as_slice(), &[2.5, 3.5, 4.5]); // column means
///
/// // Row max minus row min: both sides are 2 × 1.
/// assert_eq!(ag!(>#.x - <#.x).as_slice(), &[2.0, 2.0]);
///
/// // Largest running total of each column.
/// assert_eq!(ag!(>#+#:x).as_slice(), &[5.0, 7.0, 9.0]);
///
/// // Transpose and matrix product.
/// let y = Array::from_rows([[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]);
/// assert_eq!(ag!(x @ y).as_slice(), &[4.0, 5.0, 10.0, 11.0]);
/// assert_eq!(ag!(~y @ ~x), ag!(~(x @ y)));
///
/// // `&` keeps an operand for later.
/// assert_eq!(ag!(+#.(&x * &x)).as_slice(), &[14.0, 77.0]);
/// assert_eq!(x.shape(), (2, 3));
/// ```
///
/// A shape mismatch is a compile error:
///
/// ```compile_fail,E0308
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
/// let _ = ag!(>#x - <#.x); // 1 × 3 minus 2 × 1
/// ```
///
/// So is a matrix product whose inner sizes differ:
///
/// ```compile_fail,E0308
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
/// let _ = ag!(x @ x); // 2 × 3 times 2 × 3
/// ```
///
/// An unsupported symbol is a compile error that lists what is supported:
///
/// ```text
/// error: ag!: `%#` is not a symbol. Symbols: +# *# -# /# ># <# reduce down
///        columns, '#.' along rows, …
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(%#x); // no remainder reduction
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(^#x); // not a symbol
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(#x); // `#` needs a function
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(x +#x); // write `x + +#x`
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(x == x); // comparisons go in `{ }`
/// ```
#[macro_export]
macro_rules! ag {
    // More than 16 tokens: too long to try as one loop.
    ($t0:tt $t1:tt $t2:tt $t3:tt $t4:tt $t5:tt $t6:tt $t7:tt $t8:tt $t9:tt $t10:tt $t11:tt $t12:tt $t13:tt $t14:tt $t15:tt $($t:tt)+) => {
        $crate::__ag!(@pre [@bin [] [] [] []] $t0 $t1 $t2 $t3 $t4 $t5 $t6 $t7 $t8 $t9 $t10 $t11 $t12 $t13 $t14 $t15 $($t)+)
    };
    ($($t:tt)*) => {
        $crate::__ag!(@fz [[x x x x x x x x x x x x] all [$($t)*]] [] [] [] $($t)*)
    };
}
