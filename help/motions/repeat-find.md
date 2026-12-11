# ; and ,: repeat f, t, F, T

`[count];`, `[count],`

`;` repeats the last |f|, |t|, |F| or |T|. `,` repeats it in the other
direction. A repeated `t` skips the char right next to the cursor, so
`t.;` goes on to the next `.`.
