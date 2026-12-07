Solution in TI-basic

:{0}→L₁
:{0}→L₃
:For(S,1,3)
:0→dim(L₂)
:For(I,1,dim(L₁))
:L₁(I)→V
:For(K,1,9)
:If K=1:9V→W
:If K=2:Then
:If V=0:Then:3→W:Else
:0→R:1→P:V→T
:While T>0
:T-10iPart(T/10)→D
:If D=0:3→D
:R+P*D→R
:iPart(T/10)→T
:10P→P
:End:R→W:End:End
:If K=3:iPart(V/3)→W
:If K=4:5V→W
:If K=5:10V+5→W
:If K=6:Then
:0→R:1→P:V→T
:While T>0
:R+P*(T-8iPart(T/8))→R
:iPart(T/8)→T
:10P→P
:End:R→W:End
:If K=7:Then
:0→R:1→P:V→T
:While T>0
:T-10iPart(T/10)→D
:If D=1:9→D
:R+P*D→R
:iPart(T/10)→T
:10P→P
:End:R→W:End
:If K=8:10V+9→W
:If K=9:iPart(V/10)→W
:If 0=sum(L₃=W):Then
:W→L₃(1+dim(L₃))
:W→L₂(1+dim(L₂))
:End
:End
:End
:L₂→L₁
:End
:Disp sum(L₃)
