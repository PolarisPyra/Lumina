
../../Margrete.exe:     file format pei-x86-64


Disassembly of section .text:

00000001400182a0 <.text+0x172a0>:
   1400182a0:	4c 8b dc             	mov    r11,rsp
   1400182a3:	55                   	push   rbp
   1400182a4:	53                   	push   rbx
   1400182a5:	56                   	push   rsi
   1400182a6:	57                   	push   rdi
   1400182a7:	41 55                	push   r13
   1400182a9:	41 56                	push   r14
   1400182ab:	49 8d 6b 88          	lea    rbp,[r11-0x78]
   1400182af:	48 81 ec 48 01 00 00 	sub    rsp,0x148
   1400182b6:	48 8b 05 03 97 3d 00 	mov    rax,QWORD PTR [rip+0x3d9703]        # 0x1403f19c0
   1400182bd:	48 33 c4             	xor    rax,rsp
   1400182c0:	48 89 45 e0          	mov    QWORD PTR [rbp-0x20],rax
   1400182c4:	4c 8b c2             	mov    r8,rdx
   1400182c7:	4d 89 63 18          	mov    QWORD PTR [r11+0x18],r12
   1400182cb:	48 8d 54 24 70       	lea    rdx,[rsp+0x70]
   1400182d0:	4d 89 7b c8          	mov    QWORD PTR [r11-0x38],r15
   1400182d4:	4c 8b f1             	mov    r14,rcx
   1400182d7:	e8 44 30 00 00       	call   0x14001b320
   1400182dc:	41 8b 86 b0 00 00 00 	mov    eax,DWORD PTR [r14+0xb0]
   1400182e3:	49 8b 7e 28          	mov    rdi,QWORD PTR [r14+0x28]
   1400182e7:	83 e8 10             	sub    eax,0x10
   1400182ea:	83 f8 05             	cmp    eax,0x5
   1400182ed:	76 56                	jbe    0x140018345
   1400182ef:	0f 28 45 80          	movaps xmm0,XMMWORD PTR [rbp-0x80]
   1400182f3:	49 8b 9e 98 02 00 00 	mov    rbx,QWORD PTR [r14+0x298]
   1400182fa:	0f 11 45 d0          	movups XMMWORD PTR [rbp-0x30],xmm0
   1400182fe:	66 0f 7e c1          	movd   ecx,xmm0
   140018302:	66 0f 73 d8 08       	psrldq xmm0,0x8
   140018307:	66 0f 7e c0          	movd   eax,xmm0
   14001830b:	03 c1                	add    eax,ecx
   14001830d:	48 8d 4c 24 60       	lea    rcx,[rsp+0x60]
   140018312:	99                   	cdq
   140018313:	2b c2                	sub    eax,edx
   140018315:	48 8d 55 d0          	lea    rdx,[rbp-0x30]
   140018319:	d1 f8                	sar    eax,1
   14001831b:	83 c0 02             	add    eax,0x2
   14001831e:	89 45 d0             	mov    DWORD PTR [rbp-0x30],eax
   140018321:	83 c0 02             	add    eax,0x2
   140018324:	89 45 d8             	mov    DWORD PTR [rbp-0x28],eax
   140018327:	e8 20 cd 0e 00       	call   0x14010504c
   14001832c:	4c 8b c3             	mov    r8,rbx
   14001832f:	48 8d 54 24 60       	lea    rdx,[rsp+0x60]
   140018334:	48 8b cf             	mov    rcx,rdi
   140018337:	e8 30 e6 0e 00       	call   0x14010696c
   14001833c:	83 45 90 05          	add    DWORD PTR [rbp-0x70],0x5
   140018340:	e9 17 04 00 00       	jmp    0x14001875c
   140018345:	49 8b 9e 88 02 00 00 	mov    rbx,QWORD PTR [r14+0x288]
   14001834c:	48 8d 55 b0          	lea    rdx,[rbp-0x50]
   140018350:	44 0f 29 84 24 10 01 	movaps XMMWORD PTR [rsp+0x110],xmm8
   140018357:	00 00 
   140018359:	48 8d 4d d0          	lea    rcx,[rbp-0x30]
   14001835d:	44 0f 29 8c 24 00 01 	movaps XMMWORD PTR [rsp+0x100],xmm9
   140018364:	00 00 
   140018366:	44 0f 29 94 24 f0 00 	movaps XMMWORD PTR [rsp+0xf0],xmm10
   14001836d:	00 00 
   14001836f:	e8 d8 cc 0e 00       	call   0x14010504c
   140018374:	4c 8b c3             	mov    r8,rbx
   140018377:	48 8d 55 d0          	lea    rdx,[rbp-0x30]
   14001837b:	48 8b cf             	mov    rcx,rdi
   14001837e:	e8 e9 e5 0e 00       	call   0x14010696c
   140018383:	41 83 be b0 00 00 00 	cmp    DWORD PTR [r14+0xb0],0x14
   14001838a:	14 
   14001838b:	4d 8d be b8 02 00 00 	lea    r15,[r14+0x2b8]
   140018392:	49 8b 7e 28          	mov    rdi,QWORD PTR [r14+0x28]
   140018396:	49 8d b6 b0 02 00 00 	lea    rsi,[r14+0x2b0]
   14001839d:	75 05                	jne    0x1400183a4
   14001839f:	49 8b 1f             	mov    rbx,QWORD PTR [r15]
   1400183a2:	eb 03                	jmp    0x1400183a7
   1400183a4:	48 8b 1e             	mov    rbx,QWORD PTR [rsi]
   1400183a7:	0f 29 b4 24 30 01 00 	movaps XMMWORD PTR [rsp+0x130],xmm6
   1400183ae:	00 
   1400183af:	48 8d 54 24 70       	lea    rdx,[rsp+0x70]
   1400183b4:	48 8d 4d d0          	lea    rcx,[rbp-0x30]
   1400183b8:	0f 29 bc 24 20 01 00 	movaps XMMWORD PTR [rsp+0x120],xmm7
   1400183bf:	00 
   1400183c0:	e8 87 cc 0e 00       	call   0x14010504c
   1400183c5:	4c 8b c3             	mov    r8,rbx
   1400183c8:	48 8d 55 d0          	lea    rdx,[rbp-0x30]
   1400183cc:	48 8b cf             	mov    rcx,rdi
   1400183cf:	e8 98 e5 0e 00       	call   0x14010696c
   1400183d4:	45 33 e4             	xor    r12d,r12d
   1400183d7:	4c 89 64 24 60       	mov    QWORD PTR [rsp+0x60],r12
   1400183dc:	4c 89 64 24 58       	mov    QWORD PTR [rsp+0x58],r12
   1400183e1:	e8 22 d6 0e 00       	call   0x140105a08
   1400183e6:	45 33 c0             	xor    r8d,r8d
   1400183e9:	33 d2                	xor    edx,edx
   1400183eb:	48 8b c8             	mov    rcx,rax
   1400183ee:	48 8b d8             	mov    rbx,rax
   1400183f1:	e8 f6 e6 0e 00       	call   0x140106aec
   1400183f6:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   1400183fa:	48 8d 54 24 60       	lea    rdx,[rsp+0x60]
   1400183ff:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018402:	ff 50 50             	call   QWORD PTR [rax+0x50]
   140018405:	48 8b 4c 24 60       	mov    rcx,QWORD PTR [rsp+0x60]
   14001840a:	f3 44 0f 10 05 f9 01 	movss  xmm8,DWORD PTR [rip+0x3801f9]        # 0x14039860c
   140018411:	38 00 
   140018413:	f3 44 0f 10 0d d4 02 	movss  xmm9,DWORD PTR [rip+0x3802d4]        # 0x1403986f0
   14001841a:	38 00 
   14001841c:	f3 44 0f 10 15 33 03 	movss  xmm10,DWORD PTR [rip+0x380333]        # 0x140398758
   140018423:	38 00 
   140018425:	48 85 c9             	test   rcx,rcx
   140018428:	0f 84 0d 01 00 00    	je     0x14001853b
   14001842e:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018431:	48 8d 54 24 58       	lea    rdx,[rsp+0x58]
   140018436:	ff 90 88 00 00 00    	call   QWORD PTR [rax+0x88]
   14001843c:	4c 8b 4c 24 58       	mov    r9,QWORD PTR [rsp+0x58]
   140018441:	4d 85 c9             	test   r9,r9
   140018444:	0f 84 e1 00 00 00    	je     0x14001852b
   14001844a:	8b 4c 24 70          	mov    ecx,DWORD PTR [rsp+0x70]
   14001844e:	45 33 c0             	xor    r8d,r8d
   140018451:	03 4c 24 78          	add    ecx,DWORD PTR [rsp+0x78]
   140018455:	49 8b 01             	mov    rax,QWORD PTR [r9]
   140018458:	66 0f 6e f9          	movd   xmm7,ecx
   14001845c:	8b 4c 24 74          	mov    ecx,DWORD PTR [rsp+0x74]
   140018460:	03 4c 24 7c          	add    ecx,DWORD PTR [rsp+0x7c]
   140018464:	0f 5b ff             	cvtdq2ps xmm7,xmm7
   140018467:	66 0f 6e f1          	movd   xmm6,ecx
   14001846b:	49 8b c9             	mov    rcx,r9
   14001846e:	0f 5b f6             	cvtdq2ps xmm6,xmm6
   140018471:	f3 41 0f 59 f8       	mulss  xmm7,xmm8
   140018476:	f3 41 0f 59 f0       	mulss  xmm6,xmm8
   14001847b:	0f 28 c7             	movaps xmm0,xmm7
   14001847e:	0f 28 ce             	movaps xmm1,xmm6
   140018481:	f3 41 0f 5c c9       	subss  xmm1,xmm9
   140018486:	0f 14 c1             	unpcklps xmm0,xmm1
   140018489:	66 48 0f 7e c2       	movq   rdx,xmm0
   14001848e:	ff 50 28             	call   QWORD PTR [rax+0x28]
   140018491:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   140018496:	f3 41 0f 58 f1       	addss  xmm6,xmm9
   14001849b:	0f 28 c7             	movaps xmm0,xmm7
   14001849e:	f3 41 0f 5c c2       	subss  xmm0,xmm10
   1400184a3:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   1400184a6:	0f 14 c6             	unpcklps xmm0,xmm6
   1400184a9:	66 48 0f 7e c2       	movq   rdx,xmm0
   1400184ae:	ff 50 50             	call   QWORD PTR [rax+0x50]
   1400184b1:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   1400184b6:	f3 41 0f 58 fa       	addss  xmm7,xmm10
   1400184bb:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   1400184be:	0f 14 fe             	unpcklps xmm7,xmm6
   1400184c1:	66 48 0f 7e fa       	movq   rdx,xmm7
   1400184c6:	ff 50 50             	call   QWORD PTR [rax+0x50]
   1400184c9:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   1400184ce:	ba 01 00 00 00       	mov    edx,0x1
   1400184d3:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   1400184d6:	ff 50 40             	call   QWORD PTR [rax+0x40]
   1400184d9:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   1400184de:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   1400184e1:	ff 50 48             	call   QWORD PTR [rax+0x48]
   1400184e4:	41 83 be b0 00 00 00 	cmp    DWORD PTR [r14+0xb0],0x14
   1400184eb:	14 
   1400184ec:	49 8b 46 28          	mov    rax,QWORD PTR [r14+0x28]
   1400184f0:	48 8b 48 08          	mov    rcx,QWORD PTR [rax+0x8]
   1400184f4:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   1400184f7:	75 09                	jne    0x140018502
   1400184f9:	4d 8b 86 a8 02 00 00 	mov    r8,QWORD PTR [r14+0x2a8]
   140018500:	eb 07                	jmp    0x140018509
   140018502:	4d 8b 86 a0 02 00 00 	mov    r8,QWORD PTR [r14+0x2a0]
   140018509:	4d 8b 40 28          	mov    r8,QWORD PTR [r8+0x28]
   14001850d:	45 33 c9             	xor    r9d,r9d
   140018510:	48 8b 54 24 60       	mov    rdx,QWORD PTR [rsp+0x60]
   140018515:	ff 90 b8 00 00 00    	call   QWORD PTR [rax+0xb8]
   14001851b:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   140018520:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018523:	ff 50 10             	call   QWORD PTR [rax+0x10]
   140018526:	4c 89 64 24 58       	mov    QWORD PTR [rsp+0x58],r12
   14001852b:	48 8b 4c 24 60       	mov    rcx,QWORD PTR [rsp+0x60]
   140018530:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018533:	ff 50 10             	call   QWORD PTR [rax+0x10]
   140018536:	4c 89 64 24 60       	mov    QWORD PTR [rsp+0x60],r12
   14001853b:	41 83 be b0 00 00 00 	cmp    DWORD PTR [r14+0xb0],0x15
   140018542:	15 
   140018543:	48 8d 55 a0          	lea    rdx,[rbp-0x60]
   140018547:	49 8b 7e 28          	mov    rdi,QWORD PTR [r14+0x28]
   14001854b:	48 8d 4d d0          	lea    rcx,[rbp-0x30]
   14001854f:	49 0f 44 f7          	cmove  rsi,r15
   140018553:	48 8b 1e             	mov    rbx,QWORD PTR [rsi]
   140018556:	e8 f1 ca 0e 00       	call   0x14010504c
   14001855b:	4c 8b c3             	mov    r8,rbx
   14001855e:	48 8d 55 d0          	lea    rdx,[rbp-0x30]
   140018562:	48 8b cf             	mov    rcx,rdi
   140018565:	e8 02 e4 0e 00       	call   0x14010696c
   14001856a:	4c 89 64 24 60       	mov    QWORD PTR [rsp+0x60],r12
   14001856f:	4c 89 64 24 58       	mov    QWORD PTR [rsp+0x58],r12
   140018574:	e8 8f d4 0e 00       	call   0x140105a08
   140018579:	45 33 c0             	xor    r8d,r8d
   14001857c:	33 d2                	xor    edx,edx
   14001857e:	48 8b c8             	mov    rcx,rax
   140018581:	48 8b d8             	mov    rbx,rax
   140018584:	e8 63 e5 0e 00       	call   0x140106aec
   140018589:	48 8b 4b 18          	mov    rcx,QWORD PTR [rbx+0x18]
   14001858d:	48 8d 54 24 60       	lea    rdx,[rsp+0x60]
   140018592:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018595:	ff 50 50             	call   QWORD PTR [rax+0x50]
   140018598:	48 8b 4c 24 60       	mov    rcx,QWORD PTR [rsp+0x60]
   14001859d:	48 85 c9             	test   rcx,rcx
   1400185a0:	0f 84 09 01 00 00    	je     0x1400186af
   1400185a6:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   1400185a9:	48 8d 54 24 58       	lea    rdx,[rsp+0x58]
   1400185ae:	ff 90 88 00 00 00    	call   QWORD PTR [rax+0x88]
   1400185b4:	4c 8b 4c 24 58       	mov    r9,QWORD PTR [rsp+0x58]
   1400185b9:	4d 85 c9             	test   r9,r9
   1400185bc:	0f 84 dd 00 00 00    	je     0x14001869f
   1400185c2:	8b 4d a0             	mov    ecx,DWORD PTR [rbp-0x60]
   1400185c5:	45 33 c0             	xor    r8d,r8d
   1400185c8:	03 4d a8             	add    ecx,DWORD PTR [rbp-0x58]
   1400185cb:	49 8b 01             	mov    rax,QWORD PTR [r9]
   1400185ce:	66 0f 6e f9          	movd   xmm7,ecx
   1400185d2:	8b 4d a4             	mov    ecx,DWORD PTR [rbp-0x5c]
   1400185d5:	03 4d ac             	add    ecx,DWORD PTR [rbp-0x54]
   1400185d8:	0f 5b ff             	cvtdq2ps xmm7,xmm7
   1400185db:	66 0f 6e f1          	movd   xmm6,ecx
   1400185df:	49 8b c9             	mov    rcx,r9
   1400185e2:	0f 5b f6             	cvtdq2ps xmm6,xmm6
   1400185e5:	f3 41 0f 59 f8       	mulss  xmm7,xmm8
   1400185ea:	f3 41 0f 59 f0       	mulss  xmm6,xmm8
   1400185ef:	0f 28 c7             	movaps xmm0,xmm7
   1400185f2:	0f 28 ce             	movaps xmm1,xmm6
   1400185f5:	f3 41 0f 58 c9       	addss  xmm1,xmm9
   1400185fa:	0f 14 c1             	unpcklps xmm0,xmm1
   1400185fd:	66 48 0f 7e c2       	movq   rdx,xmm0
   140018602:	ff 50 28             	call   QWORD PTR [rax+0x28]
   140018605:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   14001860a:	f3 41 0f 5c f1       	subss  xmm6,xmm9
   14001860f:	0f 28 c7             	movaps xmm0,xmm7
   140018612:	f3 41 0f 5c c2       	subss  xmm0,xmm10
   140018617:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14001861a:	0f 14 c6             	unpcklps xmm0,xmm6
   14001861d:	66 48 0f 7e c2       	movq   rdx,xmm0
   140018622:	ff 50 50             	call   QWORD PTR [rax+0x50]
   140018625:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   14001862a:	f3 41 0f 58 fa       	addss  xmm7,xmm10
   14001862f:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018632:	0f 14 fe             	unpcklps xmm7,xmm6
   140018635:	66 48 0f 7e fa       	movq   rdx,xmm7
   14001863a:	ff 50 50             	call   QWORD PTR [rax+0x50]
   14001863d:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   140018642:	ba 01 00 00 00       	mov    edx,0x1
   140018647:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14001864a:	ff 50 40             	call   QWORD PTR [rax+0x40]
   14001864d:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   140018652:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018655:	ff 50 48             	call   QWORD PTR [rax+0x48]
   140018658:	41 83 be b0 00 00 00 	cmp    DWORD PTR [r14+0xb0],0x15
   14001865f:	15 
   140018660:	49 8b 46 28          	mov    rax,QWORD PTR [r14+0x28]
   140018664:	48 8b 48 08          	mov    rcx,QWORD PTR [rax+0x8]
   140018668:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14001866b:	75 09                	jne    0x140018676
   14001866d:	4d 8b 86 a8 02 00 00 	mov    r8,QWORD PTR [r14+0x2a8]
   140018674:	eb 07                	jmp    0x14001867d
   140018676:	4d 8b 86 a0 02 00 00 	mov    r8,QWORD PTR [r14+0x2a0]
   14001867d:	4d 8b 40 28          	mov    r8,QWORD PTR [r8+0x28]
   140018681:	45 33 c9             	xor    r9d,r9d
   140018684:	48 8b 54 24 60       	mov    rdx,QWORD PTR [rsp+0x60]
   140018689:	ff 90 b8 00 00 00    	call   QWORD PTR [rax+0xb8]
   14001868f:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   140018694:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140018697:	ff 50 10             	call   QWORD PTR [rax+0x10]
   14001869a:	4c 89 64 24 58       	mov    QWORD PTR [rsp+0x58],r12
   14001869f:	48 8b 4c 24 60       	mov    rcx,QWORD PTR [rsp+0x60]
   1400186a4:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   1400186a7:	ff 50 10             	call   QWORD PTR [rax+0x10]
   1400186aa:	4c 89 64 24 60       	mov    QWORD PTR [rsp+0x60],r12
   1400186af:	49 8b 7e 28          	mov    rdi,QWORD PTR [r14+0x28]
   1400186b3:	48 8d 55 90          	lea    rdx,[rbp-0x70]
   1400186b7:	49 8b 9e 88 02 00 00 	mov    rbx,QWORD PTR [r14+0x288]
   1400186be:	48 8d 4d d0          	lea    rcx,[rbp-0x30]
   1400186c2:	e8 85 c9 0e 00       	call   0x14010504c
   1400186c7:	4c 8b c3             	mov    r8,rbx
   1400186ca:	48 8d 55 d0          	lea    rdx,[rbp-0x30]
   1400186ce:	48 8b cf             	mov    rcx,rdi
   1400186d1:	e8 96 e2 0e 00       	call   0x14010696c
   1400186d6:	8b 45 9c             	mov    eax,DWORD PTR [rbp-0x64]
   1400186d9:	2b 45 94             	sub    eax,DWORD PTR [rbp-0x6c]
   1400186dc:	44 0f 28 94 24 f0 00 	movaps xmm10,XMMWORD PTR [rsp+0xf0]
   1400186e3:	00 00 
   1400186e5:	44 0f 28 8c 24 00 01 	movaps xmm9,XMMWORD PTR [rsp+0x100]
   1400186ec:	00 00 
   1400186ee:	44 0f 28 84 24 10 01 	movaps xmm8,XMMWORD PTR [rsp+0x110]
   1400186f5:	00 00 
   1400186f7:	0f 28 bc 24 20 01 00 	movaps xmm7,XMMWORD PTR [rsp+0x120]
   1400186fe:	00 
   1400186ff:	0f 28 b4 24 30 01 00 	movaps xmm6,XMMWORD PTR [rsp+0x130]
   140018706:	00 
   140018707:	83 f8 14             	cmp    eax,0x14
   14001870a:	7e 50                	jle    0x14001875c
   14001870c:	f3 0f 10 0d 7c ff 37 	movss  xmm1,DWORD PTR [rip+0x37ff7c]        # 0x140398690
   140018713:	00 
   140018714:	48 8d 4d d0          	lea    rcx,[rbp-0x30]
   140018718:	49 8b 76 28          	mov    rsi,QWORD PTR [r14+0x28]
   14001871c:	0f 28 d1             	movaps xmm2,xmm1
   14001871f:	49 8b be 98 02 00 00 	mov    rdi,QWORD PTR [r14+0x298]
   140018726:	e8 f5 c8 0e 00       	call   0x140105020
   14001872b:	48 8d 55 80          	lea    rdx,[rbp-0x80]
   14001872f:	48 8b d8             	mov    rbx,rax
   140018732:	48 8d 4c 24 30       	lea    rcx,[rsp+0x30]
   140018737:	e8 10 c9 0e 00       	call   0x14010504c
   14001873c:	4c 8b c3             	mov    r8,rbx
   14001873f:	48 8d 54 24 30       	lea    rdx,[rsp+0x30]
   140018744:	48 8d 4c 24 40       	lea    rcx,[rsp+0x40]
   140018749:	e8 be c9 0e 00       	call   0x14010510c
   14001874e:	4c 8b c7             	mov    r8,rdi
   140018751:	48 8b d0             	mov    rdx,rax
   140018754:	48 8b ce             	mov    rcx,rsi
   140018757:	e8 68 e2 0e 00       	call   0x1401069c4
   14001875c:	49 8b 46 20          	mov    rax,QWORD PTR [r14+0x20]
   140018760:	be f0 00 00 00       	mov    esi,0xf0
   140018765:	41 bd 03 00 00 00    	mov    r13d,0x3
   14001876b:	4c 8b a0 f0 01 00 00 	mov    r12,QWORD PTR [rax+0x1f0]
   140018772:	4c 8b b8 e8 01 00 00 	mov    r15,QWORD PTR [rax+0x1e8]
   140018779:	4d 3b fc             	cmp    r15,r12
   14001877c:	0f 84 0c 01 00 00    	je     0x14001888e
   140018782:	49 8b 46 08          	mov    rax,QWORD PTR [r14+0x8]
   140018786:	48 85 c0             	test   rax,rax
   140018789:	74 75                	je     0x140018800
   14001878b:	49 83 7e 20 00       	cmp    QWORD PTR [r14+0x20],0x0
   140018790:	74 6e                	je     0x140018800
   140018792:	8b 40 48             	mov    eax,DWORD PTR [rax+0x48]
   140018795:	83 f8 01             	cmp    eax,0x1
   140018798:	75 04                	jne    0x14001879e
   14001879a:	8b fe                	mov    edi,esi
   14001879c:	eb 67                	jmp    0x140018805
   14001879e:	83 f8 02             	cmp    eax,0x2
   1400187a1:	75 07                	jne    0x1400187aa
   1400187a3:	bf a0 00 00 00       	mov    edi,0xa0
   1400187a8:	eb 5b                	jmp    0x140018805
   1400187aa:	41 3b c5             	cmp    eax,r13d
   1400187ad:	75 07                	jne    0x1400187b6
   1400187af:	bf 78 00 00 00       	mov    edi,0x78
   1400187b4:	eb 4f                	jmp    0x140018805
   1400187b6:	83 f8 04             	cmp    eax,0x4
   1400187b9:	75 07                	jne    0x1400187c2
   1400187bb:	bf 60 00 00 00       	mov    edi,0x60
   1400187c0:	eb 43                	jmp    0x140018805
   1400187c2:	83 f8 05             	cmp    eax,0x5
   1400187c5:	75 07                	jne    0x1400187ce
   1400187c7:	bf 30 00 00 00       	mov    edi,0x30
   1400187cc:	eb 37                	jmp    0x140018805
   1400187ce:	83 f8 06             	cmp    eax,0x6
   1400187d1:	75 07                	jne    0x1400187da
   1400187d3:	bf 18 00 00 00       	mov    edi,0x18
   1400187d8:	eb 2b                	jmp    0x140018805
   1400187da:	83 f8 07             	cmp    eax,0x7
   1400187dd:	75 07                	jne    0x1400187e6
   1400187df:	bf 0c 00 00 00       	mov    edi,0xc
   1400187e4:	eb 1f                	jmp    0x140018805
   1400187e6:	83 f8 08             	cmp    eax,0x8
   1400187e9:	75 07                	jne    0x1400187f2
   1400187eb:	bf 06 00 00 00       	mov    edi,0x6
   1400187f0:	eb 13                	jmp    0x140018805
   1400187f2:	83 f8 09             	cmp    eax,0x9
   1400187f5:	bf e0 01 00 00       	mov    edi,0x1e0
   1400187fa:	41 0f 4d fd          	cmovge edi,r13d
   1400187fe:	eb 05                	jmp    0x140018805
   140018800:	bf e0 01 00 00       	mov    edi,0x1e0
   140018805:	49 8b 4e 20          	mov    rcx,QWORD PTR [r14+0x20]
   140018809:	49 8b d7             	mov    rdx,r15
   14001880c:	8b 5d 9c             	mov    ebx,DWORD PTR [rbp-0x64]
   14001880f:	2b 5d 94             	sub    ebx,DWORD PTR [rbp-0x6c]
   140018812:	48 8b 89 80 01 00 00 	mov    rcx,QWORD PTR [rcx+0x180]
   140018819:	e8 42 23 03 00       	call   0x14004ab60
   14001881e:	44 8b 4d 9c          	mov    r9d,DWORD PTR [rbp-0x64]
   140018822:	48 8d 4c 24 30       	lea    rcx,[rsp+0x30]
   140018827:	03 c7                	add    eax,edi
   140018829:	49 8b 7e 28          	mov    rdi,QWORD PTR [r14+0x28]
   14001882d:	0f af c3             	imul   eax,ebx
   140018830:	49 8b 9e 18 01 00 00 	mov    rbx,QWORD PTR [r14+0x118]
   140018837:	99                   	cdq
   140018838:	f7 7d c0             	idiv   DWORD PTR [rbp-0x40]
   14001883b:	8b 55 98             	mov    edx,DWORD PTR [rbp-0x68]
   14001883e:	44 2b c8             	sub    r9d,eax
   140018841:	66 0f 6e da          	movd   xmm3,edx
   140018845:	41 8d 41 04          	lea    eax,[r9+0x4]
   140018849:	66 0f 6e c0          	movd   xmm0,eax
   14001884d:	41 8d 41 fc          	lea    eax,[r9-0x4]
   140018851:	66 0f 6e d0          	movd   xmm2,eax
   140018855:	8d 42 fb             	lea    eax,[rdx-0x5]
   140018858:	66 0f 6e c8          	movd   xmm1,eax
   14001885c:	0f 5b c0             	cvtdq2ps xmm0,xmm0
   14001885f:	0f 5b c9             	cvtdq2ps xmm1,xmm1
   140018862:	0f 5b db             	cvtdq2ps xmm3,xmm3
   140018865:	0f 5b d2             	cvtdq2ps xmm2,xmm2
   140018868:	f3 0f 11 44 24 20    	movss  DWORD PTR [rsp+0x20],xmm0
   14001886e:	e8 11 c8 0e 00       	call   0x140105084
   140018873:	4c 8b c3             	mov    r8,rbx
   140018876:	48 8b d0             	mov    rdx,rax
   140018879:	48 8b cf             	mov    rcx,rdi
   14001887c:	e8 eb e0 0e 00       	call   0x14010696c
   140018881:	49 83 c7 18          	add    r15,0x18
   140018885:	4d 3b fc             	cmp    r15,r12
   140018888:	0f 85 f4 fe ff ff    	jne    0x140018782
   14001888e:	8b 55 9c             	mov    edx,DWORD PTR [rbp-0x64]
   140018891:	2b 55 94             	sub    edx,DWORD PTR [rbp-0x6c]
   140018894:	49 8b 4e 08          	mov    rcx,QWORD PTR [r14+0x8]
   140018898:	4c 8b bc 24 40 01 00 	mov    r15,QWORD PTR [rsp+0x140]
   14001889f:	00 
   1400188a0:	4c 8b a4 24 90 01 00 	mov    r12,QWORD PTR [rsp+0x190]
   1400188a7:	00 
   1400188a8:	48 85 c9             	test   rcx,rcx
   1400188ab:	74 71                	je     0x14001891e
   1400188ad:	49 83 7e 20 00       	cmp    QWORD PTR [r14+0x20],0x0
   1400188b2:	74 6a                	je     0x14001891e
   1400188b4:	8b 41 48             	mov    eax,DWORD PTR [rcx+0x48]
   1400188b7:	83 f8 01             	cmp    eax,0x1
   1400188ba:	74 67                	je     0x140018923
   1400188bc:	83 f8 02             	cmp    eax,0x2
   1400188bf:	75 07                	jne    0x1400188c8
   1400188c1:	be a0 00 00 00       	mov    esi,0xa0
   1400188c6:	eb 5b                	jmp    0x140018923
   1400188c8:	41 3b c5             	cmp    eax,r13d
   1400188cb:	75 07                	jne    0x1400188d4
   1400188cd:	be 78 00 00 00       	mov    esi,0x78
   1400188d2:	eb 4f                	jmp    0x140018923
   1400188d4:	83 f8 04             	cmp    eax,0x4
   1400188d7:	75 07                	jne    0x1400188e0
   1400188d9:	be 60 00 00 00       	mov    esi,0x60
   1400188de:	eb 43                	jmp    0x140018923
   1400188e0:	83 f8 05             	cmp    eax,0x5
   1400188e3:	75 07                	jne    0x1400188ec
   1400188e5:	be 30 00 00 00       	mov    esi,0x30
   1400188ea:	eb 37                	jmp    0x140018923
   1400188ec:	83 f8 06             	cmp    eax,0x6
   1400188ef:	75 07                	jne    0x1400188f8
   1400188f1:	be 18 00 00 00       	mov    esi,0x18
   1400188f6:	eb 2b                	jmp    0x140018923
   1400188f8:	83 f8 07             	cmp    eax,0x7
   1400188fb:	75 07                	jne    0x140018904
   1400188fd:	be 0c 00 00 00       	mov    esi,0xc
   140018902:	eb 1f                	jmp    0x140018923
   140018904:	83 f8 08             	cmp    eax,0x8
   140018907:	75 07                	jne    0x140018910
   140018909:	be 06 00 00 00       	mov    esi,0x6
   14001890e:	eb 13                	jmp    0x140018923
   140018910:	83 f8 09             	cmp    eax,0x9
   140018913:	be e0 01 00 00       	mov    esi,0x1e0
   140018918:	41 0f 4d f5          	cmovge esi,r13d
   14001891c:	eb 05                	jmp    0x140018923
   14001891e:	be e0 01 00 00       	mov    esi,0x1e0
   140018923:	8b 41 28             	mov    eax,DWORD PTR [rcx+0x28]
   140018926:	48 8d 4c 24 30       	lea    rcx,[rsp+0x30]
   14001892b:	66 0f 6e 5d 98       	movd   xmm3,DWORD PTR [rbp-0x68]
   140018930:	03 c6                	add    eax,esi
   140018932:	66 0f 6e 4d 90       	movd   xmm1,DWORD PTR [rbp-0x70]
   140018937:	49 8b 7e 28          	mov    rdi,QWORD PTR [r14+0x28]
   14001893b:	49 8b 9e d8 00 00 00 	mov    rbx,QWORD PTR [r14+0xd8]
   140018942:	0f af c2             	imul   eax,edx
   140018945:	0f 5b db             	cvtdq2ps xmm3,xmm3
   140018948:	99                   	cdq
   140018949:	f7 7d c0             	idiv   DWORD PTR [rbp-0x40]
   14001894c:	8b 55 9c             	mov    edx,DWORD PTR [rbp-0x64]
   14001894f:	2b d0                	sub    edx,eax
   140018951:	0f 5b c9             	cvtdq2ps xmm1,xmm1
   140018954:	8d 42 01             	lea    eax,[rdx+0x1]
   140018957:	66 0f 6e c0          	movd   xmm0,eax
   14001895b:	8d 42 ff             	lea    eax,[rdx-0x1]
   14001895e:	66 0f 6e d0          	movd   xmm2,eax
   140018962:	0f 5b c0             	cvtdq2ps xmm0,xmm0
   140018965:	0f 5b d2             	cvtdq2ps xmm2,xmm2
   140018968:	f3 0f 11 44 24 20    	movss  DWORD PTR [rsp+0x20],xmm0
   14001896e:	e8 11 c7 0e 00       	call   0x140105084
   140018973:	4c 8b c3             	mov    r8,rbx
   140018976:	48 8b d0             	mov    rdx,rax
   140018979:	48 8b cf             	mov    rcx,rdi
   14001897c:	e8 eb df 0e 00       	call   0x14010696c
   140018981:	48 8b 4d e0          	mov    rcx,QWORD PTR [rbp-0x20]
   140018985:	48 33 cc             	xor    rcx,rsp
   140018988:	e8 23 3d 28 00       	call   0x14029c6b0
   14001898d:	48 81 c4 48 01 00 00 	add    rsp,0x148
   140018994:	41 5e                	pop    r14
   140018996:	41 5d                	pop    r13
   140018998:	5f                   	pop    rdi
   140018999:	5e                   	pop    rsi
   14001899a:	5b                   	pop    rbx
   14001899b:	5d                   	pop    rbp
   14001899c:	c3                   	ret
   14001899d:	cc                   	int3
   14001899e:	cc                   	int3
   14001899f:	cc                   	int3
   1400189a0:	40 55                	rex push rbp
   1400189a2:	56                   	push   rsi
   1400189a3:	41 56                	push   r14
   1400189a5:	41 57                	push   r15
   1400189a7:	48 8d 6c 24 f8       	lea    rbp,[rsp-0x8]
   1400189ac:	48 81 ec 08 01 00 00 	sub    rsp,0x108
   1400189b3:	48 8b 05 06 90 3d 00 	mov    rax,QWORD PTR [rip+0x3d9006]        # 0x1403f19c0
   1400189ba:	48 33 c4             	xor    rax,rsp
   1400189bd:	48 89 44 24 78       	mov    QWORD PTR [rsp+0x78],rax
   1400189c2:	48 8b f1             	mov    rsi,rcx
   1400189c5:	4c 8b fa             	mov    r15,rdx
   1400189c8:	48 8b 49 08          	mov    rcx,QWORD PTR [rcx+0x8]
   1400189cc:	4d 8b f0             	mov    r14,r8
   1400189cf:	ba 60 17 00 00       	mov    edx,0x1760
   1400189d4:	48 8b 81 28 01 00 00 	mov    rax,QWORD PTR [rcx+0x128]
   1400189db:	80 38 00             	cmp    BYTE PTR [rax],0x0
   1400189de:	74 06                	je     0x1400189e6
   1400189e0:	80 79 30 00          	cmp    BYTE PTR [rcx+0x30],0x0
   1400189e4:	74 1e                	je     0x140018a04
   1400189e6:	41 8b 40 24          	mov    eax,DWORD PTR [r8+0x24]
   1400189ea:	83 f8 0c             	cmp    eax,0xc
   1400189ed:	77 15                	ja     0x140018a04
   1400189ef:	0f a3 c2             	bt     edx,eax
   1400189f2:	73 10                	jae    0x140018a04
   1400189f4:	41 8b 40 28          	mov    eax,DWORD PTR [r8+0x28]
   1400189f8:	83 e8 03             	sub    eax,0x3
   1400189fb:	83 f8 01             	cmp    eax,0x1
   1400189fe:	0f 86 b2 07 00 00    	jbe    0x1400191b6
   140018a04:	41 8b 40 4c          	mov    eax,DWORD PTR [r8+0x4c]
   140018a08:	0f 57 c0             	xorps  xmm0,xmm0
   140018a0b:	f2 41 0f 2a 47 38    	cvtsi2sd xmm0,DWORD PTR [r15+0x38]
   140018a11:	41 2b 47 30          	sub    eax,DWORD PTR [r15+0x30]
   140018a15:	48 89 9c 24 48 01 00 	mov    QWORD PTR [rsp+0x148],rbx
   140018a1c:	00 
   140018a1d:	48 89 bc 24 00 01 00 	mov    QWORD PTR [rsp+0x100],rdi
   140018a24:	00 
   140018a25:	4c 89 a4 24 f8 00 00 	mov    QWORD PTR [rsp+0xf8],r12
   140018a2c:	00 
   140018a2d:	0f 57 db             	xorps  xmm3,xmm3
   140018a30:	0f 29 b4 24 e0 00 00 	movaps XMMWORD PTR [rsp+0xe0],xmm6
   140018a37:	00 
   140018a38:	0f 57 d2             	xorps  xmm2,xmm2
   140018a3b:	f2 41 0f 2a 57 04    	cvtsi2sd xmm2,DWORD PTR [r15+0x4]
   140018a41:	0f 29 bc 24 d0 00 00 	movaps XMMWORD PTR [rsp+0xd0],xmm7
   140018a48:	00 
   140018a49:	44 0f 29 84 24 c0 00 	movaps XMMWORD PTR [rsp+0xc0],xmm8
   140018a50:	00 00 
   140018a52:	f2 44 0f 10 05 1d fc 	movsd  xmm8,QWORD PTR [rip+0x37fc1d]        # 0x140398678
   140018a59:	37 00 
   140018a5b:	f2 0f 2a d8          	cvtsi2sd xmm3,eax
   140018a5f:	44 0f 29 8c 24 b0 00 	movaps XMMWORD PTR [rsp+0xb0],xmm9
   140018a66:	00 00 
   140018a68:	41 0f 28 c8          	movaps xmm1,xmm8
   140018a6c:	44 0f 29 94 24 a0 00 	movaps XMMWORD PTR [rsp+0xa0],xmm10
   140018a73:	00 00 
   140018a75:	f2 0f 5e d8          	divsd  xmm3,xmm0
   140018a79:	0f 57 c0             	xorps  xmm0,xmm0
   140018a7c:	44 0f 29 9c 24 90 00 	movaps XMMWORD PTR [rsp+0x90],xmm11
   140018a83:	00 00 
   140018a85:	f2 41 0f 2a 47 0c    	cvtsi2sd xmm0,DWORD PTR [r15+0xc]
   140018a8b:	f2 0f 5c cb          	subsd  xmm1,xmm3
   140018a8f:	f2 0f 59 d3          	mulsd  xmm2,xmm3
   140018a93:	f2 0f 59 c1          	mulsd  xmm0,xmm1
   140018a97:	f2 0f 58 c2          	addsd  xmm0,xmm2
   140018a9b:	e8 44 04 29 00       	call   0x1402a8ee4
   140018aa0:	f3 44 0f 10 1d 43 fb 	movss  xmm11,DWORD PTR [rip+0x37fb43]        # 0x1403985ec
   140018aa7:	37 00 
   140018aa9:	0f 57 ff             	xorps  xmm7,xmm7
   140018aac:	f2 0f 2c c0          	cvttsd2si eax,xmm0
   140018ab0:	0f 57 c0             	xorps  xmm0,xmm0
   140018ab3:	0f 57 c9             	xorps  xmm1,xmm1
   140018ab6:	f2 41 0f 2a 4f 08    	cvtsi2sd xmm1,DWORD PTR [r15+0x8]
   140018abc:	89 44 24 34          	mov    DWORD PTR [rsp+0x34],eax
   140018ac0:	0f 57 db             	xorps  xmm3,xmm3
   140018ac3:	f2 41 0f 2a 1f       	cvtsi2sd xmm3,DWORD PTR [r15]
   140018ac8:	f3 0f 2a f8          	cvtsi2ss xmm7,eax
   140018acc:	41 8b 46 38          	mov    eax,DWORD PTR [r14+0x38]
   140018ad0:	41 03 46 3c          	add    eax,DWORD PTR [r14+0x3c]
   140018ad4:	41 83 7e 24 04       	cmp    DWORD PTR [r14+0x24],0x4
   140018ad9:	f3 0f 2a c0          	cvtsi2ss xmm0,eax
   140018add:	44 0f 28 cf          	movaps xmm9,xmm7
   140018ae1:	44 0f 28 d7          	movaps xmm10,xmm7
   140018ae5:	f3 44 0f 5c 0d 02 fc 	subss  xmm9,DWORD PTR [rip+0x37fc02]        # 0x1403986f0
   140018aec:	37 00 
   140018aee:	f3 44 0f 58 15 f9 fb 	addss  xmm10,DWORD PTR [rip+0x37fbf9]        # 0x1403986f0
   140018af5:	37 00 
   140018af7:	f3 41 0f 59 c3       	mulss  xmm0,xmm11
   140018afc:	0f 5a d0             	cvtps2pd xmm2,xmm0
   140018aff:	41                   	rex.B
