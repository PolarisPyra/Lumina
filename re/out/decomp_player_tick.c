=== FUN_14000b470 14000b470

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14000b470(undefined4 *param_1)

{
  int iVar1;
  double *pdVar2;
  bool bVar3;
  bool bVar4;
  bool bVar5;
  int iVar6;
  undefined4 uVar7;
  double *pdVar8;
  
  if (*(longlong *)(param_1 + 0x1e) != 0) {
    bVar3 = false;
    bVar4 = false;
    iVar6 = FUN_1402a8e70();
    *(double *)(param_1 + 0xc) =
         (double)((float)(iVar6 - param_1[0x12]) * (float)param_1[0x15] + (float)(int)param_1[0x13])
         / _DAT_140398740;
    uVar7 = FUN_140048bd0(*(undefined8 *)(*(longlong *)(param_1 + 0x1e) + 0x180));
    param_1[6] = uVar7;
    pdVar8 = *(double **)(param_1 + 0x18);
    pdVar2 = *(double **)(param_1 + 0x1a);
    bVar5 = false;
    if (pdVar8 != pdVar2) {
      do {
        bVar4 = bVar5;
        if (*(char *)(pdVar8 + 3) == '\0') {
          if (*pdVar8 < *(double *)(param_1 + 0xc) || *pdVar8 == *(double *)(param_1 + 0xc)) {
            iVar1 = *(int *)(pdVar8 + 1);
            *(undefined1 *)(pdVar8 + 3) = 1;
            if (iVar1 == 0) {
              bVar3 = true;
            }
            else if (iVar1 == 1) {
              iVar1 = *(int *)(pdVar8 + 2);
              param_1[7] = iVar1;
              param_1[8] = *(undefined4 *)((longlong)pdVar8 + 0x14);
              if ((*(char *)(param_1 + 0x16) == '\0') &&
                 ((DAT_1404066db != '\0' ||
                  (((*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x1e) + 0x180) + 0x23a) != '\0'
                    && (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x1e) + 0x180) + 0x239) ==
                        '\0')) && (iVar1 == 0)))))) {
                BASS_ChannelPlay(param_1[1],1);
              }
              bVar4 = true;
            }
            else if (iVar1 == 2) {
              bVar4 = true;
              *(double *)(param_1 + 10) = pdVar8[2];
            }
            else if (iVar1 == 3) {
              param_1[0x10] = param_1[0x10] + 1;
              bVar4 = true;
            }
            else if (iVar1 == 4) {
              BASS_ChannelPlay(param_1[2],0);
            }
          }
        }
        pdVar8 = pdVar8 + 4;
        bVar5 = bVar4;
      } while (pdVar8 != pdVar2);
      if (bVar3) {
        BASS_ChannelPlay(*param_1,1);
      }
    }
    if (*(double *)(param_1 + 0xe) <= *(double *)(param_1 + 0xc)) {
      if (*(char *)((longlong)param_1 + 0x11) != '\0') {
        if (param_1[2] != 0) {
          BASS_ChannelStop();
        }
        if (*(longlong *)(param_1 + 0x1e) != 0) {
          FUN_14000b6b0(param_1,2);
        }
        timeKillEvent(param_1[0x28]);
        param_1[0x28] = 0;
        *(undefined1 *)((longlong)param_1 + 0x11) = 0;
      }
      FUN_14000b6b0(param_1,7);
    }
    if ((DAT_140406700 == '\0') ||
       (_DAT_140398628 <= (double)(iVar6 - param_1[0x14]) / _DAT_140398740)) {
      FUN_14000b6b0(param_1,3);
      param_1[0x14] = iVar6;
    }
    if (bVar4) {
      FUN_14000b6b0(param_1,5);
      return;
    }
  }
  return;
}


=== FUN_14000b970 14000b970

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14000b970(double *param_1,double *param_2,longlong param_3,undefined1 param_4)

{
  double dVar1;
  double dVar2;
  double dVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  double dVar7;
  double dVar8;
  double *pdVar9;
  double *pdVar10;
  double *pdVar11;
  ulonglong uVar12;
  longlong lVar13;
  double *pdVar14;
  longlong lVar15;
  undefined1 auStack_a8 [32];
  undefined1 local_88;
  double *local_78;
  double *pdStack_70;
  double local_68;
  double dStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  uVar12 = (longlong)param_2 - (longlong)param_1;
  while( true ) {
    if ((longlong)(uVar12 & 0xffffffffffffffe0) < 0x401) {
      pdVar14 = param_1;
      if (param_1 != param_2) {
        while (pdVar14 = pdVar14 + 4, pdVar14 != param_2) {
          dVar2 = *pdVar14;
          dVar3 = pdVar14[1];
          dVar7 = pdVar14[2];
          dVar8 = pdVar14[3];
          if (*param_1 <= dVar2) {
            dVar1 = pdVar14[-4];
            pdVar11 = pdVar14 + -4;
            pdVar10 = pdVar14;
            while (pdVar9 = pdVar11, dVar2 < dVar1) {
              dVar1 = pdVar9[1];
              *pdVar10 = *pdVar9;
              pdVar10[1] = dVar1;
              dVar1 = pdVar9[3];
              pdVar10[2] = pdVar9[2];
              pdVar10[3] = dVar1;
              pdVar11 = pdVar9 + -4;
              pdVar10 = pdVar9;
              dVar1 = pdVar9[-4];
            }
            *pdVar10 = dVar2;
            pdVar10[1] = dVar3;
            pdVar10[2] = dVar7;
            pdVar10[3] = dVar8;
          }
          else {
            FUN_1402d2760(param_1 + 4,param_1);
            *param_1 = dVar2;
            param_1[1] = dVar3;
            param_1[2] = dVar7;
            param_1[3] = dVar8;
          }
        }
      }
      return;
    }
    if (param_3 < 1) break;
    FUN_14000bf00(&local_78,param_1,param_2,param_4);
    pdVar10 = pdStack_70;
    pdVar14 = local_78;
    param_3 = (param_3 >> 1) + (param_3 >> 2);
    if ((longlong)((longlong)local_78 - (longlong)param_1 & 0xffffffffffffffe0U) <
        (longlong)((longlong)param_2 - (longlong)pdStack_70 & 0xffffffffffffffe0U)) {
      FUN_14000b970(param_1,local_78,param_3,param_4);
      param_1 = pdVar10;
      pdVar14 = param_2;
    }
    else {
      FUN_14000b970(pdStack_70,param_2,param_3,param_4);
    }
    uVar12 = (longlong)pdVar14 - (longlong)param_1;
    param_2 = pdVar14;
  }
  lVar15 = (longlong)param_2 - (longlong)param_1 >> 5;
  lVar13 = (longlong)param_2 - (longlong)param_1 >> 6;
  if (0 < lVar13) {
    pdVar14 = param_1 + lVar13 * 4;
    do {
      local_78 = (double *)pdVar14[-4];
      pdStack_70 = (double *)pdVar14[-3];
      lVar13 = lVar13 + -1;
      local_68 = pdVar14[-2];
      dStack_60 = pdVar14[-1];
      local_88 = param_4;
      FUN_14000c2a0(param_1,lVar13,lVar15,&local_78);
      pdVar14 = pdVar14 + -4;
    } while (0 < lVar13);
  }
  if (lVar15 < 2) {
    return;
  }
  do {
    pdVar14 = param_2 + -4;
    local_78 = (double *)*pdVar14;
    pdStack_70 = (double *)param_2[-3];
    local_68 = param_2[-2];
    dStack_60 = param_2[-1];
    uVar4 = *(undefined4 *)((longlong)param_1 + 4);
    uVar5 = *(undefined4 *)(param_1 + 1);
    uVar6 = *(undefined4 *)((longlong)param_1 + 0xc);
    *(undefined4 *)pdVar14 = *(undefined4 *)param_1;
    *(undefined4 *)((longlong)param_2 + -0x1c) = uVar4;
    *(undefined4 *)(param_2 + -3) = uVar5;
    *(undefined4 *)((longlong)param_2 + -0x14) = uVar6;
    uVar4 = *(undefined4 *)((longlong)param_1 + 0x14);
    uVar5 = *(undefined4 *)(param_1 + 3);
    uVar6 = *(undefined4 *)((longlong)param_1 + 0x1c);
    *(undefined4 *)(param_2 + -2) = *(undefined4 *)(param_1 + 2);
    *(undefined4 *)((longlong)param_2 + -0xc) = uVar4;
    *(undefined4 *)(param_2 + -1) = uVar5;
    *(undefined4 *)((longlong)param_2 + -4) = uVar6;
    local_88 = param_4;
    FUN_14000c2a0(param_1,0,(longlong)pdVar14 - (longlong)param_1 >> 5,&local_78);
    param_2 = pdVar14;
  } while (0x3f < (longlong)((longlong)pdVar14 - (longlong)param_1 & 0xffffffffffffffe0U));
  return;
}


