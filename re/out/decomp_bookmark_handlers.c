=== FUN_1400e2090 1400e2090

/* WARNING: Function: __chkstk replaced with injection: alloca_probe */
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e2090(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  uchar auVar3 [8];
  ulonglong uVar4;
  ulonglong uVar5;
  ulonglong uVar6;
  ulong uVar7;
  int iVar8;
  HRESULT HVar9;
  undefined4 *puVar10;
  undefined8 uVar11;
  ulonglong *puVar12;
  longlong lVar13;
  undefined4 uVar14;
  undefined1 auStack_12b8 [32];
  undefined4 local_1298;
  undefined4 uStack_1294;
  undefined4 uStack_1290;
  undefined4 uStack_128c;
  undefined4 local_1288;
  undefined4 uStack_1284;
  undefined4 uStack_1280;
  undefined4 uStack_127c;
  undefined4 local_1278;
  undefined4 uStack_1274;
  undefined4 uStack_1270;
  undefined4 uStack_126c;
  undefined4 local_1268;
  undefined4 uStack_1264;
  undefined4 uStack_1260;
  undefined4 uStack_125c;
  undefined4 local_1258;
  undefined4 uStack_1254;
  undefined4 uStack_1250;
  undefined4 uStack_124c;
  undefined4 local_1248;
  undefined4 uStack_1244;
  undefined4 uStack_1240;
  undefined4 uStack_123c;
  undefined4 local_1238;
  undefined4 uStack_1234;
  undefined4 uStack_1230;
  undefined4 uStack_122c;
  undefined4 local_1228;
  undefined4 uStack_1224;
  undefined4 uStack_1220;
  undefined4 uStack_121c;
  undefined1 local_1218 [32];
  undefined1 local_11f8 [32];
  undefined1 local_11d8 [32];
  undefined1 local_11b8 [32];
  undefined1 local_1198 [32];
  undefined1 local_1178 [32];
  undefined1 local_1158 [32];
  GUID local_1138;
  ulonglong local_1128;
  ulonglong uStack_1120;
  undefined8 local_1118;
  uchar auStack_1110 [8];
  undefined4 local_1108;
  undefined8 local_1100;
  undefined8 uStack_10f8;
  undefined8 local_10f0;
  undefined8 uStack_10e8;
  undefined4 local_10e0;
  undefined8 local_10d8;
  uchar auStack_10d0 [8];
  undefined4 local_10c8;
  undefined4 local_10c0;
  undefined4 uStack_10bc;
  undefined4 uStack_10b8;
  undefined4 uStack_10b4;
  undefined4 local_10b0;
  undefined4 uStack_10ac;
  undefined4 uStack_10a8;
  undefined4 uStack_10a4;
  undefined4 local_10a0;
  undefined1 local_1098 [432];
  undefined1 local_ee8 [16];
  undefined8 *local_ed8;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_12b8;
  FUN_1402d2e00(local_1098,0,0x1050);
  FUN_14003a260(local_1098);
  local_1118 = 0;
  auStack_1110[0] = '\0';
  auStack_1110[1] = '\0';
  auStack_1110[2] = '\0';
  auStack_1110[3] = '\0';
  auStack_1110[4] = '\0';
  auStack_1110[5] = '\0';
  auStack_1110[6] = '\0';
  auStack_1110[7] = '\0';
  local_1108 = 0;
  uStack_10f8 = (uchar  [8])0x0;
  local_10f0 = 0;
  uStack_10e8 = 7;
  local_1100 = 0;
  local_10e0 = 0;
  FUN_140048df0(*(undefined8 *)(*(longlong *)(param_1 + 0xe8) + 0x180),&local_1138,
                *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
  FUN_140005450(&local_1278,local_1138._4_4_);
  uVar7 = local_1138.Data1;
  FUN_140005450(&local_1258,local_1138.Data1 + 1);
  puVar10 = (undefined4 *)FUN_140008910(&local_1258,&DAT_1403484c0,2);
  local_1298 = *puVar10;
  uStack_1294 = puVar10[1];
  uStack_1290 = puVar10[2];
  uStack_128c = puVar10[3];
  local_1288 = puVar10[4];
  uStack_1284 = puVar10[5];
  uStack_1280 = puVar10[6];
  uStack_127c = puVar10[7];
  *(undefined8 *)(puVar10 + 4) = 0;
  *(undefined8 *)(puVar10 + 6) = 7;
  *(undefined2 *)puVar10 = 0;
  FUN_140007f40(&local_10d8,local_1288,&local_1298,&local_1278);
  FUN_140002a40(&local_1298);
  FUN_140002a40(&local_1258);
  FUN_140002a40(&local_1278);
  uVar14 = FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0xe8) + 0x180),
                         *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
  iVar8 = FUN_140008b20(&DAT_14034851c,uVar14);
  FUN_140003e70(&local_1298,(longlong)iVar8,0);
  puVar10 = &local_1298;
  if (7 < CONCAT44(uStack_127c,uStack_1280)) {
    puVar10 = (undefined4 *)CONCAT44(uStack_1294,local_1298);
  }
  FUN_140008b80(puVar10,(longlong)iVar8 + 1,&DAT_14034851c,uVar14);
  FUN_140005450(local_1198,local_1138._4_4_);
  FUN_140005450(local_11b8,uVar7 + 1);
  lVar13 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
  uVar11 = FUN_140008990(local_1158,
                         (*(longlong *)(lVar13 + 0x3e0) - *(longlong *)(lVar13 + 0x3d8) >> 6) + 1);
  uVar11 = FUN_140007b30(local_1178,&DAT_1403484e0,uVar11);
  puVar10 = (undefined4 *)FUN_140008910(uVar11,&DAT_1403484d8,3);
  local_1258 = *puVar10;
  uStack_1254 = puVar10[1];
  uStack_1250 = puVar10[2];
  uStack_124c = puVar10[3];
  local_1248 = puVar10[4];
  uStack_1244 = puVar10[5];
  uStack_1240 = puVar10[6];
  uStack_123c = puVar10[7];
  *(undefined8 *)(puVar10 + 4) = 0;
  *(undefined8 *)(puVar10 + 6) = 7;
  *(undefined2 *)puVar10 = 0;
  FUN_140007f40(local_11d8,local_1248,&local_1258,local_11b8);
  puVar10 = (undefined4 *)FUN_140008910(local_11d8,&DAT_1403484c0,2);
  local_1278 = *puVar10;
  uStack_1274 = puVar10[1];
  uStack_1270 = puVar10[2];
  uStack_126c = puVar10[3];
  local_1268 = puVar10[4];
  uStack_1264 = puVar10[5];
  uStack_1260 = puVar10[6];
  uStack_125c = puVar10[7];
  *(undefined8 *)(puVar10 + 4) = 0;
  *(undefined8 *)(puVar10 + 6) = 7;
  *(undefined2 *)puVar10 = 0;
  FUN_140007f40(local_11f8,local_1268,&local_1278,local_1198);
  puVar10 = (undefined4 *)FUN_140008910(local_11f8,&DAT_140348514,2);
  local_1238 = *puVar10;
  uStack_1234 = puVar10[1];
  uStack_1230 = puVar10[2];
  uStack_122c = puVar10[3];
  local_1228 = puVar10[4];
  uStack_1224 = puVar10[5];
  uStack_1220 = puVar10[6];
  uStack_121c = puVar10[7];
  *(undefined8 *)(puVar10 + 4) = 0;
  *(undefined8 *)(puVar10 + 6) = 7;
  *(undefined2 *)puVar10 = 0;
  FUN_140007f40(local_1218,local_1228,&local_1238,&local_1298);
  puVar12 = (ulonglong *)FUN_140008910(local_1218,&DAT_1403484d0,3);
  uVar4 = *puVar12;
  auVar3 = *(uchar (*) [8])(puVar12 + 1);
  uVar5 = puVar12[2];
  uVar6 = puVar12[3];
  puVar12[2] = 0;
  puVar12[3] = 7;
  *(undefined2 *)puVar12 = 0;
  local_1138._0_8_ = uVar4;
  local_1138.Data4 = auVar3;
  if (7 < uStack_10e8) {
    local_1128 = uVar5;
    uStack_1120 = uVar6;
    if (0xfff < uStack_10e8 * 2 + 2) {
      if (0x1f < (local_1100 - *(longlong *)(local_1100 + -8)) - 8) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_1100 + -8),uStack_10e8 * 2 + 0x29);
      }
    }
    FUN_140004c40();
  }
  local_1128 = 0;
  uStack_1120 = 7;
  local_1138._0_8_ = local_1138._0_8_ & 0xffffffffffff0000;
  local_1100 = uVar4;
  uStack_10f8 = auVar3;
  local_10f0 = uVar5;
  uStack_10e8 = uVar6;
  FUN_140002a40(&local_1138);
  FUN_140002a40(local_1218);
  FUN_140002a40(&local_1238);
  FUN_140002a40(local_11f8);
  FUN_140002a40(&local_1278);
  FUN_140002a40(local_11d8);
  FUN_140002a40(&local_1258);
  FUN_140002a40(local_1178);
  FUN_140002a40(local_1158);
  FUN_140002a40(local_11b8);
  FUN_140002a40(local_1198);
  FUN_140002a40(&local_1298);
  FUN_140002a40(&local_10d8);
  local_1108 = *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28);
  local_10e0 = 0xffffffff;
  lVar13 = *(longlong *)(param_1 + 0xe8);
  if (*(longlong *)(lVar13 + 0x188) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar13 + 0x188) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_1138._0_8_ = *(undefined8 *)(lVar13 + 0x180);
  auVar3 = *(uchar (*) [8])(lVar13 + 0x188);
  local_1138.Data4 = auVar3;
  FUN_140007970(local_ee8,&local_1138);
  local_ed8 = &local_1118;
  if (auVar3 != (uchar  [8])0x0) {
    LOCK();
    plVar2 = (longlong *)((longlong)auVar3 + 8);
    iVar8 = *(int *)plVar2;
    *(int *)plVar2 = *(int *)plVar2 + -1;
    UNLOCK();
    if (iVar8 == 1) {
      (*(code *)**(undefined8 **)auVar3)(auVar3);
      LOCK();
      piVar1 = (int *)((longlong)auVar3 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*(longlong *)auVar3 + 8))(auVar3);
      }
    }
  }
  lVar13 = FUN_1400ff748(local_1098);
  if (lVar13 == 1) {
    HVar9 = CoCreateGuid(&local_1138);
    if (HVar9 == 0) {
      local_1118 = CONCAT17((undefined1)local_1138.Data3,
                            CONCAT16(local_1138.Data3._1_1_,
                                     CONCAT15((undefined1)local_1138.Data2,
                                              CONCAT14(local_1138.Data2._1_1_,
                                                       CONCAT13((undefined1)local_1138.Data1,
                                                                CONCAT12(local_1138.Data1._1_1_,
                                                                         CONCAT11(local_1138.Data1.
                                                                                  _2_1_,local_1138.
                                                                                        Data1._3_1_)
                                                                        ))))));
      auStack_1110[0] = local_1138.Data4[0];
      auStack_1110[1] = local_1138.Data4[1];
      auStack_1110[2] = local_1138.Data4[2];
      auStack_1110[3] = local_1138.Data4[3];
      auStack_1110[4] = local_1138.Data4[4];
      auStack_1110[5] = local_1138.Data4[5];
      auStack_1110[6] = local_1138.Data4[6];
      auStack_1110[7] = local_1138.Data4[7];
    }
    local_10d8 = local_1118;
    auStack_10d0[0] = auStack_1110[0];
    auStack_10d0[1] = auStack_1110[1];
    auStack_10d0[2] = auStack_1110[2];
    auStack_10d0[3] = auStack_1110[3];
    auStack_10d0[4] = auStack_1110[4];
    auStack_10d0[5] = auStack_1110[5];
    auStack_10d0[6] = auStack_1110[6];
    auStack_10d0[7] = auStack_1110[7];
    local_10c8 = local_1108;
    local_10c0 = (undefined4)local_1100;
    uStack_10bc = local_1100._4_4_;
    uStack_10b8 = (undefined4)uStack_10f8;
    uStack_10b4 = uStack_10f8._4_4_;
    local_10b0 = (undefined4)local_10f0;
    uStack_10ac = local_10f0._4_4_;
    uStack_10a8 = (undefined4)uStack_10e8;
    uStack_10a4 = uStack_10e8._4_4_;
    local_10f0 = 0;
    uStack_10e8 = 7;
    local_1100 = local_1100 & 0xffffffffffff0000;
    local_10a0 = local_10e0;
    FUN_1400ca5b0(*(undefined8 *)(param_1 + 0xe8),&local_10d8);
    FUN_1401643b8(*(undefined8 *)(param_1 + 0xe8),0,0x7002,0);
  }
  FUN_140002a40(&local_1100);
  FUN_14003a3b0(local_1098);
  return;
}


=== FUN_1400e2740 1400e2740

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e2740(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined1 auStack_6d8 [40];
  undefined ***local_6b0;
  undefined **local_6a8 [40];
  undefined **local_568 [3];
  undefined1 local_550 [24];
  undefined1 local_538;
  undefined8 local_530;
  undefined8 local_528;
  undefined8 uStack_520;
  undefined1 local_518;
  undefined8 local_510;
  longlong *local_508;
  undefined8 local_500;
  longlong local_4f8;
  undefined **local_4f0 [29];
  undefined **local_408 [29];
  undefined8 local_320;
  undefined **local_318 [29];
  undefined4 local_230;
  undefined2 local_22c;
  undefined **local_228 [29];
  undefined4 local_140;
  undefined2 local_13c;
  undefined **local_138 [29];
  undefined4 local_50;
  undefined2 local_4c;
  longlong local_48 [4];
  
  local_48[2] = DAT_1403f19c0 ^ (ulonglong)auStack_6d8;
  FUN_1402d2e00(local_6a8,0,0x670);
  FUN_140102524(local_6a8,0x217,0);
  local_538 = 1;
  local_530 = 0;
  local_528 = 0;
  uStack_520 = 0;
  local_518 = 1;
  local_510 = 0;
  local_508 = (longlong *)0x0;
  local_6a8[0] = CDialogEditBookmarks::vftable;
  local_500 = 0;
  local_4f8 = 0;
  local_6b0 = local_4f0;
  CWnd::CWnd((CWnd *)local_4f0);
  local_4f0[0] = CDarkListCtrl::vftable;
  CWnd::CWnd((CWnd *)local_408);
  local_408[0] = CDarkHeaderCtrl::vftable;
  local_320 = 0xffffffffffffffff;
  CWnd::CWnd((CWnd *)local_318);
  local_318[0] = CDarkButton::vftable;
  local_230 = 0;
  local_22c = 0x101;
  CWnd::CWnd((CWnd *)local_228);
  local_228[0] = CDarkButton::vftable;
  local_140 = 0;
  local_13c = 0x101;
  CWnd::CWnd((CWnd *)local_138);
  local_138[0] = CDarkButton::vftable;
  local_50 = 0;
  local_4c = 0x101;
  local_48[0] = 0;
  local_48[1] = 0;
  local_48[0] = FUN_1400f3188(0x58);
  *(longlong *)local_48[0] = local_48[0];
  *(longlong *)(local_48[0] + 8) = local_48[0];
  *(longlong *)(local_48[0] + 0x10) = local_48[0];
  *(undefined2 *)(local_48[0] + 0x18) = 0x101;
  local_500 = *(undefined8 *)(param_1 + 0xe8);
  local_4f8 = param_1;
  FUN_1400ff748(local_6a8);
  local_6a8[0] = CDialogEditBookmarks::vftable;
  FUN_1400078f0(local_48);
  local_138[0] = CDarkButton::vftable;
  FUN_140128d5c(local_138);
  local_228[0] = CDarkButton::vftable;
  FUN_140128d5c(local_228);
  local_318[0] = CDarkButton::vftable;
  FUN_140128d5c(local_318);
  local_4f0[0] = CDarkListCtrl::vftable;
  local_408[0] = CDarkHeaderCtrl::vftable;
  FUN_140102c58(local_408);
  FUN_140102cc4(local_4f0);
  plVar5 = local_508;
  if (local_508 != (longlong *)0x0) {
    LOCK();
    plVar1 = local_508 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*local_508)(local_508);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  FUN_1400053a0(&local_530);
  FUN_1401019cc(local_550);
  local_568[0] = CBrush::vftable;
  FUN_140006010(local_568);
  FUN_1400fefd0(local_6a8);
  return;
}


